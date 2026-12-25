//! MIDI realtime clock for the emulated XT, generated from the host transport.
//!
//! The XT can slave its arpeggio and tempo-synced LFOs and delays to MIDI clock. This turns the
//! host's tempo and play position into the bytes such a master sends: 24 clock ticks per beat at
//! their exact positions inside the audio block, Start or Song Position Pointer + Continue when
//! playback begins, Stop when it ends, and a Stop/Start again when the host jumps (loop wrap,
//! relocate).
//!
//! Allocation-free: a block's messages go into a fixed [`Block`].

/// Clock ticks per beat (quarter note).
const PPQN: f64 = 24.0;
/// Song Position Pointer counts sixteenth notes: 4 per beat.
const SIXTEENTHS_PER_BEAT: f64 = 4.0;
/// A host position further than this from where the previous block ended is a jump. One tick is
/// well above float noise in the host's position and well below any real relocate.
const JUMP_TOLERANCE_BEATS: f64 = 1.0 / PPQN;
/// Positions closer to the start of the song than this are the start (Start, not a pointer).
const SONG_START_BEATS: f64 = 1.0 / (2.0 * PPQN);
/// Rounding slack when turning a tick position into a tick index.
const EPSILON: f64 = 1e-6;

const CLOCK: u8 = 0xF8;
const START: u8 = 0xFA;
const CONTINUE: u8 = 0xFB;
const STOP: u8 = 0xFC;
const SONG_POSITION: u8 = 0xF2;

/// Most messages one block can hold. A 999 BPM host at a 16384-frame block makes about 150 ticks,
/// so this has room to spare; anything beyond it is dropped.
pub const CAPACITY: usize = 256;

/// What the host says about its transport for one block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transport {
    /// Tempo in beats per minute, if the host reports one.
    pub tempo: Option<f64>,
    pub playing: bool,
    /// Position of the block's first frame, in beats, if the host reports one.
    pub pos_beats: Option<f64>,
}

/// One MIDI message and the frame of the block it applies at.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Msg {
    pub offset: u32,
    pub bytes: [u8; 3],
    pub len: u8,
}

/// The messages of one block, in offset order.
pub struct Block {
    msgs: [Msg; CAPACITY],
    len: usize,
}

impl Default for Block {
    fn default() -> Self {
        Self { msgs: [Msg::default(); CAPACITY], len: 0 }
    }
}

impl Block {
    pub fn clear(&mut self) {
        self.len = 0;
    }

    #[must_use]
    pub fn as_slice(&self) -> &[Msg] {
        &self.msgs[..self.len]
    }

    fn push(&mut self, offset: u32, bytes: [u8; 3], len: u8) {
        if let Some(slot) = self.msgs.get_mut(self.len) {
            *slot = Msg { offset, bytes, len };
            self.len += 1;
        }
    }
}

/// Turns transport state into clock bytes, block by block.
#[derive(Debug)]
pub struct ClockGen {
    /// Keep sending ticks at the host tempo while the transport is stopped.
    free_run: bool,
    /// Start (or Continue) was sent and no Stop since.
    running: bool,
    /// Beat position the host should report at the start of the next block.
    expected: f64,
    /// Index of the next tick to send, counted in ticks from the start of the song.
    next_tick: i64,
    /// Frames until the next free-running tick, measured from the start of the next block.
    free_gap: f64,
}

impl ClockGen {
    #[must_use]
    pub const fn new(free_run: bool) -> Self {
        Self { free_run, running: false, expected: 0.0, next_tick: 0, free_gap: 0.0 }
    }

    /// Whether Start or Continue is in effect, so a receiver is playing along.
    #[must_use]
    #[cfg(test)]
    pub const fn running(&self) -> bool {
        self.running
    }

    /// Forget the transport. The next playing block starts afresh. Call when the host's transport
    /// cannot be trusted any more (the plugin was deactivated).
    pub const fn reset(&mut self) {
        self.running = false;
        self.free_gap = 0.0;
    }

    /// The messages for a block of `frames` frames at `rate` Hz, appended to `out`.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "offsets are clamped into the block")]
    pub fn block(&mut self, t: Transport, frames: u32, rate: f64, out: &mut Block) {
        let Some(tempo) = t.tempo.filter(|b| b.is_finite() && *b > 0.0) else {
            // No tempo: nothing to follow. Tell a running receiver to stop.
            self.stop(out, 0);
            return;
        };
        if frames == 0 || !(rate.is_finite() && rate > 0.0) {
            return;
        }
        let ticks_per_frame = tempo / 60.0 * PPQN / rate;
        let last = frames - 1;
        let offset_of =
            |ticks_from_start: f64| (ticks_from_start / ticks_per_frame).round().clamp(0.0, f64::from(last)) as u32;

        if !t.playing {
            self.stop(out, 0);
            if self.free_run {
                let gap = 1.0 / ticks_per_frame;
                while self.free_gap < f64::from(frames) {
                    out.push(self.free_gap as u32, [CLOCK, 0, 0], 1);
                    self.free_gap += gap;
                }
                self.free_gap -= f64::from(frames);
            }
            return;
        }

        let mut start_beats = t.pos_beats.unwrap_or(if self.running { self.expected } else { 0.0 });
        if self.running && (start_beats - self.expected).abs() > JUMP_TOLERANCE_BEATS {
            self.stop(out, 0);
        }
        if !self.running {
            if start_beats < -SONG_START_BEATS {
                // A count-in: nothing starts until the song position reaches zero.
                let crossing = -start_beats * PPQN;
                if crossing >= f64::from(frames) * ticks_per_frame {
                    self.expected = start_beats + f64::from(frames) * ticks_per_frame / PPQN;
                    return;
                }
                let at = offset_of(crossing);
                out.push(at, [START, 0, 0], 1);
                self.next_tick = 0;
                self.running = true;
                self.free_gap = 0.0;
                let ticks = -crossing;
                self.emit_ticks(out, ticks, ticks_per_frame, frames, offset_of);
                self.expected = (ticks + f64::from(frames) * ticks_per_frame) / PPQN;
                return;
            }
            start_beats = start_beats.max(0.0);
            self.begin(start_beats, out);
        }
        let start_ticks = start_beats * PPQN;
        self.emit_ticks(out, start_ticks, ticks_per_frame, frames, offset_of);
        self.expected = (start_ticks + f64::from(frames) * ticks_per_frame) / PPQN;
    }

    /// Start, or a pointer and Continue, for playback that begins at `start_beats` now.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "positions are far below 2^14 sixteenths"
    )]
    fn begin(&mut self, start_beats: f64, out: &mut Block) {
        if start_beats < SONG_START_BEATS {
            out.push(0, [START, 0, 0], 1);
            self.next_tick = 0;
        } else {
            // The pointer counts whole sixteenths, rounded down; the ticks stay on the host's grid.
            let sixteenths = ((start_beats * SIXTEENTHS_PER_BEAT + EPSILON).floor() as u32).min(0x3FFF);
            out.push(0, [SONG_POSITION, (sixteenths & 0x7F) as u8, (sixteenths >> 7) as u8], 3);
            out.push(0, [CONTINUE, 0, 0], 1);
            self.next_tick = (start_beats * PPQN - EPSILON).ceil() as i64;
        }
        self.running = true;
        self.free_gap = 0.0;
    }

    /// Stop a running receiver at `offset`.
    fn stop(&mut self, out: &mut Block, offset: u32) {
        if self.running {
            out.push(offset, [STOP, 0, 0], 1);
            self.running = false;
            self.free_gap = 0.0;
        }
    }

    /// Every tick from `next_tick` that falls before the block's end. A tick that lies before the
    /// block (the host moved on without it) goes out at the block's first frame.
    #[allow(clippy::cast_precision_loss, reason = "tick indices are far below 2^52")]
    fn emit_ticks(
        &mut self,
        out: &mut Block,
        start_ticks: f64,
        ticks_per_frame: f64,
        frames: u32,
        offset_of: impl Fn(f64) -> u32,
    ) {
        let end_ticks = start_ticks + f64::from(frames) * ticks_per_frame;
        while (self.next_tick as f64) < end_ticks - EPSILON {
            out.push(offset_of(self.next_tick as f64 - start_ticks), [CLOCK, 0, 0], 1);
            self.next_tick += 1;
        }
    }
}

