//! One instance: the settings the pages and MPC share, the V-Synth XT engine, and the calls of the MPC wrapper (wrapper/engine.h).
//!
//! The synth runs on the engine's own thread (upstream/crates/engine) a fixed time ahead; MPC's audio thread only takes finished sound from a
//! queue, so a heavy patch can never hold up MPC itself. One watching thread for all instances starts and stops engines, follows the patch and fetches the synth's own screen.
use crate::gen_::{K, N, PAGES, PRM, VERSION}; use crate::store::{self, Bank, Prog}; use crate::synth; use crate::up::clock::{Block, ClockGen, Transport};
use vxt_engine::{AudioPort, CardMode, Config, Engine, EngineHandle, PanelInput, StateRequester, Status, SynthState, p00::{BODY_LEN, PatchFile, ram_to_file}, synth_state};
use std::cell::UnsafeCell; use std::ffi::{CStr, c_char, c_int, c_void}; use std::sync::{Arc, Mutex, MutexGuard, atomic::{AtomicBool, AtomicI32, AtomicU8, AtomicU32, AtomicU64, AtomicUsize, Ordering::*}}; use std::time::Duration;

pub const RING: usize = 8192; pub const OWN0: usize = K::k1 as usize; pub const NOWN: usize = N - OWN0;
/// Per project, not per patch: which system runs (V-Synth or a V-Card), how far ahead, whose tempo.
pub const OPT: [(&str, i32, i32); 3] = [("system", 2, 0), ("buffer", 2, 0), ("sync", 1, 1)];
#[derive(Clone)] pub struct M { pub st: SynthState, pub reference: SynthState, pub has: bool, pub zone: usize, pub prog: usize, pub bank: Arc<Bank>, pub name: String, pub opt: [i32; 3], pub own: [i32; NOWN], pub undo: Vec<Prog>, pub hold: bool, body: Prog, orig: Prog, edited: bool, last_edit: f64, loading: Option<(u16, f64)>, put_at: f64, scratch: u16, want: bool }
impl M {
    pub fn get(&self, k: usize) -> i32 { if k == K::preset as usize { return self.prog as i32; } if (K::h1 as usize..K::o1sw as usize).contains(&k) { return self.get(synth::home(&self.st, self.zone, k - K::h1 as usize).0); } if k >= OWN0 { return self.own[k - OWN0]; } synth::at(k).map_or(0, |e| (e.get)(&self.st, self.zone)) }
}
pub struct Ov { pub kind: u8, pub title: String, pub path: Vec<(String, std::path::PathBuf)>, pub list: Vec<(String, bool, std::path::PathBuf)>, pub sel: usize, pub top: usize, pub text: String, pub job: u8, pub busy: bool }
/// What the pages remember per instance.
pub struct Ui { pub sel: Option<usize>, pub cur: usize, pub bank: String, pub amount: i32, pub scope: i32, pub lines: i32, pub line: usize, pub step: usize, pub brush: i32, pub fft: i32, pub hold: bool, pub bright: i32, pub dial: i32, pub ov: Option<Ov>, pub msg: String, pub msg_until: f64, pub last: Vec<(String, std::path::PathBuf)> }
pub struct Inst {
    pub id: AtomicI32, pub m: Mutex<M>, pub ui: Mutex<Ui>, pub changed: [AtomicU8; N], pub report: AtomicI32, pub fingers: AtomicI32, pub page: AtomicI32, pub wheel: AtomicI32, pub wheel_acc: AtomicI32,
    eng: Mutex<Option<EngineHandle>>, port: UnsafeCell<Option<AudioPort>>, clock: UnsafeCell<(ClockGen, Block)>, next: Mutex<Option<Option<AudioPort>>>, trash: Mutex<Vec<AudioPort>>, pub restart: AtomicBool, st: AtomicU8, pub pct: AtomicU32, pub speed: AtomicU32, pub load: AtomicU32, pub late: AtomicU64, pub lcd: Mutex<Vec<u32>>, pub midi_led: AtomicU64, pub peak_led: AtomicU64, pub fail: Mutex<String>, seen: AtomicU64, names: Mutex<Option<Arc<synth_state::SynthCatalog>>>, stat: Mutex<(f64, u64, u64)>,
    ring: Box<[AtomicU64]>, pub wpos: AtomicU64, midi: Mutex<Vec<[u8; 3]>>, song: [AtomicU64; 2], playing: AtomicBool, block: AtomicUsize, state: Mutex<Option<String>>,
}
unsafe impl Sync for Inst {} unsafe impl Send for Inst {} // `port` and `clock` belong to MPC's audio calls (render), one at a time per instance

pub static REG: Mutex<Vec<Arc<Inst>>> = Mutex::new(vec![]);
pub fn reg() -> MutexGuard<'static, Vec<Arc<Inst>>> { REG.lock().unwrap_or_else(|e| e.into_inner()) }
pub fn log(s: &str) {
    static L: Mutex<(u64, Option<std::fs::File>)> = Mutex::new((0, None)); use std::io::Write; let mut g = L.lock().unwrap_or_else(|e| e.into_inner()); if g.0 > 200_000 { return; }
    if g.1.is_none() { let d = store::lib().dir.clone(); if d.as_os_str().is_empty() { return; } g.1 = std::fs::File::create(d.join("vxt.log")).ok(); }
    let t = now(); if let Some(f) = &mut g.1 { let _ = writeln!(f, "[{:9.3}] {s}", t / 1e3); } g.0 += s.len() as u64 + 14;
}
pub fn now() -> f64 { let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 }; unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) }; t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 / 1e6 }
/// Work that may take time (files, reading the patch): one thread for all instances, off the sound and the screen.
pub fn job(f: impl FnOnce() + Send + 'static) { use std::sync::mpsc::*; static Q: Mutex<Option<Sender<Box<dyn FnOnce() + Send>>>> = Mutex::new(None); let mut g = Q.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() { let (s, r) = channel::<Box<dyn FnOnce() + Send>>(); let _ = std::thread::Builder::new().name("vxt-files".into()).spawn(move || for f in r { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)); }); *g = Some(s); } let _ = g.as_ref().unwrap().send(Box::new(f)); }
fn defaults() -> [i32; NOWN] { std::array::from_fn(|i| PRM[OWN0 + i].def) }
fn body_of(raw: &[u8]) -> Option<Arc<Vec<u8>>> { let r: &[u8; BODY_LEN] = raw.get(..BODY_LEN)?.try_into().ok()?; let mut b = ram_to_file(r).to_vec(); b[0] = 1; Some(Arc::new(b)) }

impl Inst {
    fn new() -> Self {
        let bank = store::lib().banks.first().cloned().unwrap_or_default(); let q = bank.singles.first().cloned().unwrap_or_default();
        Self { id: AtomicI32::new(-1), m: Mutex::new(M { st: SynthState::default(), reference: SynthState::default(), has: false, zone: 0, prog: 0, bank: bank.clone(), name: q.name.clone(), opt: OPT.map(|o| o.2), own: defaults(), undo: vec![], hold: false, body: q.clone(), orig: q, edited: false, last_edit: 0.0, loading: None, put_at: 0.0, scratch: 511, want: true }),
            ui: Mutex::new(Ui { sel: None, cur: 0, bank: bank.name.clone(), amount: 25, scope: 0, lines: 0, line: 0, step: 0, brush: 4, fft: 1, hold: false, bright: 100, dial: 0, ov: None, msg: String::new(), msg_until: 0.0, last: vec![] }),
            changed: [const { AtomicU8::new(0) }; N], report: AtomicI32::new(0), fingers: AtomicI32::new(0), page: AtomicI32::new(-1), wheel: AtomicI32::new(5000), wheel_acc: AtomicI32::new(0),
            eng: Mutex::new(None), port: UnsafeCell::new(None), clock: UnsafeCell::new((ClockGen::new(true), Block::default())), next: Mutex::new(None), trash: Mutex::new(Vec::with_capacity(8)), restart: AtomicBool::new(true), st: AtomicU8::new(0), pct: AtomicU32::new(0), speed: AtomicU32::new(0), load: AtomicU32::new(0), late: AtomicU64::new(0), lcd: Mutex::new(vec![0; 320 * 240]), midi_led: AtomicU64::new(0), peak_led: AtomicU64::new(0), fail: Mutex::new(String::new()), seen: AtomicU64::new(0), names: Mutex::new(None), stat: Mutex::new((0.0, 0, 0)),
            ring: (0..RING).map(|_| AtomicU64::new(0)).collect(), wpos: AtomicU64::new(0), midi: Mutex::new(Vec::with_capacity(256)), song: [const { AtomicU64::new(0) }; 2], playing: AtomicBool::new(false), block: AtomicUsize::new(128), state: Mutex::new(None) }
    }
    pub fn m(&self) -> MutexGuard<'_, M> { self.m.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn ui(&self) -> MutexGuard<'_, Ui> { self.ui.lock().unwrap_or_else(|e| e.into_inner()) }
    fn eng(&self) -> MutexGuard<'_, Option<EngineHandle>> { self.eng.lock().unwrap_or_else(|e| e.into_inner()) }
    pub fn tell(&self, k: usize) { self.changed[k].store(1, Relaxed); }
    pub fn tell_all(&self) { for k in K::preset as usize..OWN0 { self.tell(k); } self.tell(K::view as usize); }
    pub fn say(&self, s: impl Into<String>, secs: f64) { let mut u = self.ui(); u.msg = s.into(); u.msg_until = now() + secs * 1e3; }
    /// 0 no OS, 1 starting, 2 running, 3 doesn't start, 4 preparing (compiling).
    pub fn status(&self) -> u8 { self.st.load(Relaxed) }
    /// The name of a sampled wave in the synth.
    pub fn wave(&self, n: i32) -> String { if n == 0 { return "OFF".into(); } self.names.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|c| c.waves.iter().find(|w| i32::from(w.index) == n).map(|w| w.name.to_uppercase())).unwrap_or_else(|| format!("WAVE {n:03}")) }
    pub fn midi_raw(&self, b: Vec<u8>) { if let Some(e) = &*self.eng() { e.send_midi_raw(b); } }
    pub fn panel(&self, p: PanelInput) { if let Some(e) = &*self.eng() { e.send_panel_input(p); } }
    pub fn card_file(&self, act: u8) { let f = store::lib().dir.join("card.img"); if let Some(e) = &*self.eng() { match act { 0 => { e.insert_card(f); } 1 => { e.create_card(f, 128 << 20); } _ => { e.eject_card(); } } } }
    pub fn card_in(&self) -> bool { self.eng().as_ref().is_some_and(|e| e.card_status().path.is_some()) }
    fn cc(&self, c: u8, v: i32) { let mut q = self.midi.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 256 { q.push([0xB0, c, v as u8]); } }
    /// Changes one setting; `ui`: from the pages, so MPC hears of it.
    pub fn set(&self, k: usize, v: i32, ui: bool) {
        if k == K::preset as usize { self.program(v.max(0) as usize); return; } let mut m = self.m(); if k >= OWN0 { let v = v.clamp(PRM[k].min, PRM[k].max); if m.own[k - OWN0] == v { return; } m.own[k - OWN0] = v; drop(m); if ui { self.tell(k); }
            match k - OWN0 { i @ 0..=4 => self.cc([20, 21, 22, 23, 24][i], v), i if k >= K::e1 as usize => { let _ = i; self.panel(PanelInput::Knob { knob: (k - K::e1 as usize) as u8, value: v as u8 }); } _ => {} } return; }
        let z = m.zone; let src = k; let k = if (K::h1 as usize..K::o1sw as usize).contains(&k) { synth::home(&m.st, z, k - K::h1 as usize).0 } else { k }; let Some(e) = synth::at(k) else { return }; if !m.has || m.loading.is_some() { drop(m); self.tell(src); return; }
        let (lo, hi) = synth::range(&m.st, z, k); let w = v.clamp(lo, hi); let old = (e.get)(&m.st, z); if w != old { let mut b = vec![(e.set)(&mut m.st, z, w)]; if k == K::c1type as usize || k == K::c2type as usize { b.extend(synth::cosm_fill(&mut m.st, z, k == K::c2type as usize, synth::cosm_start(w as u8))); } m.last_edit = now(); m.edited = true; drop(m); for b in b { self.midi_raw(b); } } else { drop(m); }
        if ui || src != k { self.tell(k); } if ui || w != v { self.tell(src); } for i in 0..8 { let t = K::h1 as usize + i; if t != src && (ui || src == k) { self.tell(t); } } if PRM[k].key.ends_with("type") { self.tell_all(); }
    }
    pub fn edit(&self, f: impl FnOnce(&mut M) -> Vec<Vec<u8>>) { let mut m = self.m(); if !m.has || m.loading.is_some() { return; } let v = f(&mut m); m.last_edit = now(); m.edited = true; drop(m); for b in v { self.midi_raw(b); } }
    pub fn zone(&self, d: i32) { { let mut m = self.m(); m.zone = (m.zone as i32 + d).rem_euclid(16) as usize; } self.tell_all(); }
    /// Puts the wanted patch into the synth. Roland's own are chosen by number; every other goes into one of two spare slots of the running synth.
    fn put(&self) {
        let mut m = self.m(); if self.status() != 2 || m.opt[0] != 0 { m.want = true; return; } m.want = false; m.edited = false; let fac = m.bank.factory && m.prog < 510 && m.bank.singles.get(m.prog).is_some_and(|q| q.b == m.body.b);
        let slot = if fac { m.prog as u16 } else { m.scratch = if m.scratch == 511 { 510 } else { 511 }; m.scratch }; let body = m.body.b.to_vec(); m.loading = Some((slot, now())); m.put_at = now(); drop(m); if fac { self.midi_raw(synth_state::midi_select_patch(slot)); } else if let Some(e) = &*self.eng() { e.load_patches(vec![PatchFile { slot, body }]); }
    }
    pub fn program(&self, p: usize) { { let mut m = self.m(); let b = m.bank.clone(); let Some(w) = b.singles.get(p) else { drop(m); self.tell(K::preset as usize); return }; m.prog = p; m.name = w.name.clone(); m.body = w.clone(); m.orig = w.clone(); m.undo.clear(); } self.put(); { let b = self.m().bank.name.clone(); let mut u = self.ui(); u.cur = p; u.bank = b; } self.tell(K::preset as usize); }
    pub fn open_bank(&self, name: &str, p: usize) { if let Some(b) = store::bank(name) { self.m().bank = b; self.program(p); } }
    /// A whole patch in place of the present one, which UNDO brings back.
    pub fn load_patch(self: &Arc<Self>, w: Prog, undo: bool) { let s = self.clone(); job(move || { if undo { let old = s.snapshot(); let mut m = s.m(); m.undo.push(old); if m.undo.len() > 32 { m.undo.remove(0); } } { let mut m = s.m(); m.name = w.name.clone(); m.body = w; } s.put(); s.tell(K::preset as usize); }); }
    pub fn original(&self) -> Prog { self.m().orig.clone() }
    fn requester(&self) -> Option<StateRequester> { self.eng().as_ref().map(|e| e.state_requester()) }
    /// The patch as it sounds now. Waits for the synth, so never from the audio or the screen thread.
    pub fn snapshot(&self) -> Prog {
        let (edited, old, name) = { let m = self.m(); (m.edited, m.body.clone(), m.name.clone()) }; let mut p = Prog { b: old.b, name }; if !edited || self.status() != 2 { return p; }
        let t = now(); while self.eng().as_ref().is_some_and(|e| e.sysex_queued() > 0) && now() - t < 1500.0 { std::thread::sleep(Duration::from_millis(5)); } std::thread::sleep(Duration::from_millis(30));
        if let Some(Ok(Some((_, raw)))) = self.requester().map(|r| r.request_patch_memory(Duration::from_millis(800))) { if let Some(b) = body_of(&raw) { p.b = b; let mut m = self.m(); if m.last_edit < t { m.body = p.clone(); m.edited = false; } } } p
    }
    pub fn set_opt(&self, i: usize, v: i32) { { let mut m = self.m(); let v = v.clamp(0, OPT[i].1); if m.opt[i] == v { return; } m.opt[i] = v; } if i == 0 { self.restart.store(true, Relaxed); } }
    /// The latest `n` samples (left, right), oldest first.
    pub fn tap(&self, out: &mut [(f32, f32)]) { let r = self.wpos.load(Acquire); let n = out.len() as u64; for (i, o) in out.iter_mut().enumerate() { let v = self.ring[((r.wrapping_sub(n).wrapping_add(i as u64)) % RING as u64) as usize].load(Relaxed); *o = (f32::from_bits(v as u32), f32::from_bits((v >> 32) as u32)); } }
    /// Finished sound waiting for MPC, in samples (for tests).
    pub fn queued(&self) -> Option<usize> { unsafe { (*self.port.get()).as_ref().filter(|a| a.is_ready()).map(|a| a.available()) } }
    pub fn busy(&self) -> bool { let m = self.m(); !m.has || m.loading.is_some() }
    pub fn text(&self, k: usize) -> String { let m = self.m(); show(self, &m, k) }
    fn state(&self) -> String {
        let p = self.snapshot(); let card = i32::from(self.card_in()); let m = self.m(); let hex = |w: &Prog| w.b.iter().map(|x| format!("{x:02x}")).collect::<String>();
        format!("VXT 1\np {}\nname {}\nref {}\nrefname {}\nopt {}\nzone {}\nprog {}\nbank {}\nown {}\ncard {}\n", hex(&p), p.name, if m.orig.b == p.b { "=".into() } else { hex(&m.orig) }, m.orig.name, m.opt.map(|x| x.to_string()).join(" "), m.zone, m.prog, m.bank.name, m.own.map(|x| x.to_string()).join(" "), card)
    }
    fn restore(&self, t: &str) {
        fn un(s: &str) -> Option<Arc<Vec<u8>>> { let v: Vec<u8> = s.as_bytes().chunks_exact(2).filter_map(|c| u8::from_str_radix(std::str::from_utf8(c).ok()?, 16).ok()).collect(); (v.len() == BODY_LEN).then(|| Arc::new(v)) }
        if !t.starts_with("VXT ") { return; } let mut bank = None; let sys = self.m().opt[0]; { let mut m = self.m();
            for l in t.lines() { let (k, v) = l.split_once(' ').unwrap_or((l, "")); match k { "p" => if let Some(p) = un(v) { m.body = Prog { b: p.clone(), name: String::new() }; m.orig = m.body.clone(); }, "ref" => if let Some(p) = un(v) { m.orig.b = p; }, "name" => { m.name = v.into(); m.body.name = v.into(); } "refname" => m.orig.name = v.into(), "zone" => m.zone = v.parse().unwrap_or(0).min(15), "prog" => m.prog = v.parse().unwrap_or(0).min(511), "bank" => bank = Some(v.to_string()), "opt" => for (i, x) in v.split(' ').enumerate().take(3) { m.opt[i] = x.parse().unwrap_or(OPT[i].2).clamp(0, OPT[i].1); }, "own" => for (i, x) in v.split(' ').enumerate().take(NOWN) { m.own[i] = x.parse().unwrap_or(PRM[OWN0 + i].def).clamp(PRM[OWN0 + i].min, PRM[OWN0 + i].max); }, "card" => m.hold = v == "1", _ => {} } }
            if let Some(b) = bank.as_deref().and_then(store::bank) { m.bank = b; } if m.opt[0] != sys { self.restart.store(true, Relaxed); } }
        let (n, p) = { let m = self.m(); (m.bank.name.clone(), m.prog) }; { let mut u = self.ui(); u.bank = n; u.cur = p; } self.put(); self.tell_all(); for k in OWN0..N { self.tell(k); }
    }
}
/// A value as the knobs show it.
pub fn show(s: &Inst, m: &M, k: usize) -> String {
    let v = m.get(k); let k = if (K::h1 as usize..K::o1sw as usize).contains(&k) { synth::home(&m.st, m.zone, k - K::h1 as usize).0 } else { k }; if !PRM[k].opts.is_empty() { return PRM[k].opts[v.clamp(0, PRM[k].opts.len() as i32 - 1) as usize].into(); } let key = PRM[k].key;
    match key { "o1pcm" | "o2pcm" => return s.wave(v), "tempo" => return format!("{}.{}", v / 10, v % 10), "avelo" if v == 0 => return "REAL".into(), "apan" => return match v - 64 { 0 => "C".into(), d if d < 0 => format!("L{}", -d), d => format!("R{d}") }, "o1suboct" | "o2suboct" if v == 0 => return "OFF".into(), "preset" => return m.name.clone(), _ => {} }
    if let Some(x) = key.strip_prefix('x') { if x.ends_with("src") { return crate::gen_::SRC[v.clamp(0, 108) as usize].into(); } if x.ends_with("d1") || x.ends_with("d2") { return crate::gen_::DST[v.clamp(0, 78) as usize].into(); } }
    let mut lo = PRM[k].min; let (a, b) = (K::c1p1 as usize, K::c2p1 as usize); for (b0, t) in [(a, m.st.zones[m.zone].cosm1.cosm_type), (b, m.st.zones[m.zone].cosm2.cosm_type)] { if (b0..b0 + 8).contains(&k) { let q = synth::cosm_specs(t)[k - b0]; lo = q.2; if q.1 == "MODE" { return synth::TVF[v.clamp(0, 5) as usize].into(); } } }
    if lo < 0 && v > 0 { format!("+{v}") } else { v.to_string() }
}

// ---------------------------------------------------------------- the machine
/// The fast cores that are free for us: MPC keeps "Audio Processing" on the last one (open-mpc wrapper/fast_cores.h).
fn cores() -> Vec<usize> { let f: Vec<i64> = (0..64).map_while(|n| std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{n}/cpufreq/cpuinfo_max_freq")).ok()).map(|s| s.trim().parse().unwrap_or(0)).collect(); let best = f.iter().copied().max().unwrap_or(0); let mut v: Vec<usize> = (0..f.len()).filter(|&i| f[i] == best).collect(); if v.len() == f.len() { return vec![]; } if v.len() >= 3 { v.pop(); } v }
static SOUND: Mutex<Vec<i32>> = Mutex::new(vec![]);
/// The engine's sound threads say who they are when they start. They run as ordinary threads while the OS starts (minutes of full load the
/// first time) and get their place below MPC's own audio threads (round robin, 20) once they play. Threads they start stay ordinary.
fn class(c: u32) -> bool { if c == vxt_engine::qos::USER_INTERACTIVE { if let Ok(mut v) = SOUND.lock() { v.push(unsafe { libc::syscall(libc::SYS_gettid) } as i32); } } false }
fn promote() { let v = std::mem::take(&mut *SOUND.lock().unwrap_or_else(|e| e.into_inner())); let c = cores(); for t in v { unsafe { if !c.is_empty() { let mut s: libc::cpu_set_t = std::mem::zeroed(); for i in &c { libc::CPU_SET(*i, &mut s); } libc::sched_setaffinity(t, size_of::<libc::cpu_set_t>(), &s); } let p = libc::sched_param { sched_priority: 12 }; let r = libc::sched_setscheduler(t, libc::SCHED_FIFO | 0x4000_0000, &p) == 0; log(&format!("sound thread {t}: cores {c:?}, real-time {r}")); } } }
/// Whether memory can be written and then run here: the engine turns the emulated processor's program into native code.
fn can_run_new_code() -> bool { unsafe { let mut fd = libc::memfd_create(c"vxt".as_ptr(), 0x11); if fd < 0 { fd = libc::memfd_create(c"vxt".as_ptr(), 1); } if fd < 0 { return false; } let _ = libc::ftruncate(fd, 4096); let p = libc::mmap(std::ptr::null_mut(), 4096, libc::PROT_READ | libc::PROT_EXEC, libc::MAP_SHARED, fd, 0); libc::close(fd); if p == libc::MAP_FAILED { return false; } libc::munmap(p, 4096); true } }
static NATIVE: AtomicBool = AtomicBool::new(true);

fn start(s: &Arc<Inst>) {
    let old = s.eng().take(); *s.next.lock().unwrap_or_else(|e| e.into_inner()) = Some(None); drop(old); s.seen.store(0, Relaxed); { let mut m = s.m(); m.has = false; m.loading = None; m.want = true; } let (dir, os) = { let l = store::lib(); (l.dir.clone(), l.os) }; if !os { s.st.store(0, Relaxed); return; }
    if !NATIVE.load(Relaxed) { s.st.store(3, Relaxed); *s.fail.lock().unwrap() = "MPC OS DOESN'T ALLOW NATIVE CODE HERE".into(); return; }
    let (sys, buf, card) = { let m = s.m(); (m.opt[0], m.opt[1], m.hold) }; let mut c = Config::new(dir.join(store::OSZIP), dir.join("cache")); c.card = CardMode::ALL[sys as usize]; c.options.target_fill_frames = 1024 << buf; c.options.host_pull_frames = s.block.load(Relaxed).max(128); if card && dir.join("card.img").is_file() { c.pc_card = Some(dir.join("card.img")); }
    match Engine::start(c) { Ok(e) => { *s.eng() = Some(e); s.st.store(1, Relaxed); s.pct.store(0, Relaxed); } Err(e) => { s.st.store(3, Relaxed); *s.fail.lock().unwrap() = e.to_string().to_uppercase(); } }
}
/// The present state of one instance; about 30 times a second.
fn follow(s: &Arc<Inst>) {
    if s.restart.swap(false, Relaxed) { start(s); } s.trash.lock().unwrap_or_else(|e| e.into_inner()).clear(); let t = now(); let mut g = s.eng(); let Some(e) = g.as_mut() else { return };
    match e.status() {
        Status::Ready { .. } => if s.status() != 2 { promote(); let p = e.take_audio(); *s.next.lock().unwrap_or_else(|e| e.into_inner()) = Some(p); *s.names.lock().unwrap() = e.synth_catalog(); let rq = e.state_requester(); let cat = e.synth_catalog(); s.st.store(2, Relaxed); let sys = s.m().opt[0]; drop(g); log(&format!("running: {}", CardMode::ALL[sys as usize].label()));
            if sys == 0 { if !store::lib().banks.iter().any(|b| b.factory) { match rq.request_patch_memory(Duration::from_secs(3)) { Ok(Some((_, raw))) if raw.len() >= BODY_LEN * 513 => { let v = (0..512).map(|i| Prog { b: body_of(&raw[BODY_LEN * (i + 1)..]).unwrap_or_default(), name: cat.as_ref().and_then(|c| c.patches.iter().find(|p| usize::from(p.index) == i)).map_or_else(|| format!("PATCH {:03}", i + 1), |p| p.name.clone()) }).collect(); store::set_factory(v); log("512 patches of the OS read"); } r => log(&format!("the OS's patches: {:?}", r.map(|x| x.map(|y| y.1.len())))) } } s.put(); } return; },
        Status::Failed(w) => { if s.status() != 3 { log(&format!("failed: {w}")); *s.fail.lock().unwrap() = w.to_uppercase().chars().take(64).collect(); s.st.store(3, Relaxed); } return; } Status::Booting { percent } => { s.pct.store(percent as u32, Relaxed); return; } Status::Compiling { percent } => { s.st.store(4, Relaxed); s.pct.store(percent as u32, Relaxed); return; } _ => return,
    }
    let pg = s.page.load(Relaxed); let lcd = pg >= 0 && PAGES[pg as usize] == "PANEL"; e.set_framebuffer_enabled(true); e.set_hd_enabled(!lcd); if lcd { if let Some(f) = e.framebuffer() { *s.lcd.lock().unwrap_or_else(|e| e.into_inner()) = f; } }
    { let mut q = s.stat.lock().unwrap(); if t - q.0 > 700.0 { let x = e.stats(); if q.0 > 0.0 { let (c, b) = ((x.cycles - q.1.min(x.cycles)) as f64 / 240e6, (x.worker_busy_nanos - q.2.min(x.worker_busy_nanos)) as f64 / 1e9); if b > 0.001 && c > 0.05 { s.speed.store((c / b * 100.0).min(9999.0) as u32, Relaxed); s.load.store((b / (t - q.0) * 1e5).min(100.0) as u32, Relaxed); } } *q = (t, x.cycles, x.worker_busy_nanos); s.late.store(x.underrun_calls, Relaxed); } }
    if let Some(r) = e.take_card_result() { log(&format!("card: {r:?}")); let ok = !format!("{r:?}").contains("Err"); let i = e.card_status().path.is_some(); s.m().hold = i; s.say(if !ok { "THE CARD FILE CAN'T BE USED" } else if i { "PC CARD INSERTED" } else { "PC CARD OUT" }, 4.0); }
    let queue = e.sysex_queued(); if let Some(st) = e.synth_state(s.seen.load(Relaxed)) { drop(g); let mut m = s.m();
        if let Some((slot, at)) = m.loading { if (st.patch_num != slot && t - at < 6000.0) || (st.patch_name.trim() != m.name.trim() && t - at < 2500.0) { return; } }
        let arrived = m.loading.take().is_some(); let turned = m.has && !arrived && st.patch_num != m.st.patch_num; if turned && t - m.put_at < 1500.0 { return; } let quiet = t - m.last_edit > 450.0 && queue == 0; if !(arrived || turned || !m.has || quiet) { return; } s.seen.store(st.generation, Relaxed);
        if arrived || turned || !m.has { m.reference = st.clone(); if turned { m.name = st.patch_name.clone(); m.edited = true; m.last_edit = 0.0; if let Some(b) = store::lib().banks.iter().find(|b| b.factory).cloned() { m.bank = b; m.prog = usize::from(st.patch_num); m.orig = m.bank.singles.get(m.prog).cloned().unwrap_or_default(); } } if m.name.is_empty() { m.name = st.patch_name.clone(); } m.st = st; m.has = true; drop(m); s.tell_all(); }
        else { let z = m.zone; let mut any = false; for k in synth::FIRST..=synth::LAST { if let Some(x) = synth::at(k) { if (x.get)(&m.st, z) != (x.get)(&st, z) { s.tell(k); any = true; } } } if !m.st.same_params(&st) { m.edited = true; } m.st = st; drop(m); if any { for i in 0..8 { s.tell(K::h1 as usize + i); } s.tell(K::view as usize); } } }
}
fn watch() { static ON: AtomicBool = AtomicBool::new(false); if ON.swap(true, SeqCst) { return; } let _ = std::thread::Builder::new().name("vxt-watch".into()).spawn(|| { let mut rev = store::OS_REV.load(SeqCst); loop { let l = reg().clone(); let r = store::OS_REV.load(SeqCst); if r != rev { rev = r; for i in &l { i.restart.store(true, Relaxed); } } for i in &l { let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| follow(i))); }
    { let mut g = GONE.lock().unwrap_or_else(|e| e.into_inner()); g.clear(); } drop(l); std::thread::sleep(Duration::from_millis(30)); } }); }
/// Closed instances: their engines are stopped off MPC's threads.
static GONE: Mutex<Vec<EngineHandle>> = Mutex::new(vec![]);

// ---------------------------------------------------------------- the wrapper's calls
#[repr(C)] pub struct Api { create: extern "C" fn(*const c_char) -> *mut c_void, destroy: extern "C" fn(*mut c_void), midi: extern "C" fn(*mut c_void, *const u8, c_int), set: extern "C" fn(*mut c_void, *const c_char, *const c_char), get: extern "C" fn(*mut c_void, *const c_char, *mut c_char, c_int) -> c_int, render: extern "C" fn(*mut c_void, *mut i16, c_int), process: *const c_void, song: extern "C" fn(*mut c_void, f64, f64, c_int, c_int) }
unsafe impl Sync for Api {}
static API: Api = Api { create, destroy, midi: midi_in, set: set_param, get: get_param, render, process: std::ptr::null(), song };
#[unsafe(no_mangle)] pub extern "C" fn mpc_engine() -> *const Api { &API }
unsafe extern "C" { fn screen_start(); fn screen_stop(); }
fn me<'a>(p: *mut c_void) -> &'a Arc<Inst> { unsafe { &*(p as *const Arc<Inst>) } }
fn cs<'a>(p: *const c_char) -> &'a str { unsafe { CStr::from_ptr(p) }.to_str().unwrap_or("") }
fn find(k: &str) -> Option<usize> { static T: std::sync::OnceLock<std::collections::HashMap<&'static str, usize>> = std::sync::OnceLock::new(); T.get_or_init(|| PRM.iter().enumerate().map(|(i, p)| (p.key, i)).collect()).get(k).copied() }
/// Which set of MPC's knobs lies under the page: a list, or the OSC page's by the oscillator's type.
pub fn view(s: &Inst) -> i32 { if s.ui().ov.is_some() { return 1; } let p = s.page.load(Relaxed); let m = s.m(); let t = match p { 2 => m.st.zones[m.zone].osc1.osc_type, 3 => m.st.zones[m.zone].osc2.osc_type, _ => 0 }; match t { 1 => 2, 2 => 3, _ => 0 } }

extern "C" fn create(d: *const c_char) -> *mut c_void {
    store::open(std::path::Path::new(if d.is_null() { "." } else { cs(d) })); static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| { let _ = vxt_engine::qos::LINUX_CLASS.set(class); let n = can_run_new_code(); NATIVE.store(n, Relaxed); log(&format!("VXT {VERSION}, native code {n}")); });
    let s = Arc::new(Inst::new()); { let mut g = reg(); let id = (0..8).find(|i| !g.iter().any(|x| x.id.load(Relaxed) == *i)).unwrap_or(-1); s.id.store(id, Relaxed); g.push(s.clone()); }
    unsafe { screen_start(); } watch(); Box::into_raw(Box::new(s)) as *mut c_void
}
extern "C" fn destroy(p: *mut c_void) {
    let s = unsafe { *Box::from_raw(p as *mut Arc<Inst>) }; let last = { let mut g = reg(); g.retain(|x| !Arc::ptr_eq(x, &s)); g.is_empty() }; if last { unsafe { screen_stop() }; } if let Some(e) = s.eng().take() { GONE.lock().unwrap_or_else(|e| e.into_inner()).push(e); }
}
extern "C" fn midi_in(p: *mut c_void, m: *const u8, n: c_int) {
    let s = me(p); if n < 1 { return; } let mut b = [0u8; 3]; for i in 0..(n as usize).min(3) { b[i] = unsafe { *m.add(i) }; } if b[0] < 0x80 || b[0] >= 0xF0 { return; } s.midi_led.store(now() as u64, Relaxed);
    if b[0] & 0xF0 == 0xC0 && s.m().opt[0] == 0 { let i = s.clone(); let n = usize::from(b[1]); job(move || i.program(n)); return; } b[0] &= 0xF0; let mut q = s.midi.lock().unwrap_or_else(|e| e.into_inner()); if q.len() < 256 { q.push(b); }
}
extern "C" fn set_param(p: *mut c_void, k: *const c_char, v: *const c_char) {
    let (s, key, val) = (me(p), cs(k), cs(v)); if key == "state" { s.restore(val); return; } let Some(k) = find(key) else { return }; let x: f32 = val.parse().unwrap_or(0.0);
    if k == K::inst as usize || k == K::view as usize { s.tell(k); return; }
    if k == K::wheel as usize { let n = (x * 100.0) as i32; let d = n - s.wheel.swap(n, Relaxed); if d != 0 && d.abs() < 4000 && s.fingers.load(Relaxed) <= 0 { s.wheel_acc.fetch_add(d, Relaxed); } if !(1500..=8500).contains(&n) { s.wheel.store(5000, Relaxed); s.tell(k); } return; }
    s.set(k, x.round() as i32, false);
}
fn put(b: *mut c_char, n: c_int, s: &str) -> c_int { if s.len() as c_int >= n { return 0; } unsafe { std::ptr::copy_nonoverlapping(s.as_ptr() as *const c_char, b, s.len()); *b.add(s.len()) = 0; } s.len() as c_int }
extern "C" fn get_param(p: *mut c_void, k: *const c_char, b: *mut c_char, n: c_int) -> c_int {
    let (s, key) = (me(p), cs(k));
    if key == "state_size" { let t = s.state(); let l = t.len(); *s.state.lock().unwrap() = Some(t); return put(b, n, &l.to_string()); }
    if key == "state" { let t = s.state.lock().unwrap().take().unwrap_or_else(|| s.state()); return put(b, n, &t); }
    if let Some(i) = key.strip_prefix("preset:") { let i: usize = i.parse().unwrap_or(0); let t = s.m().bank.singles.get(i).map(|q| q.name.clone()); return put(b, n, &t.unwrap_or_else(|| "-".into())); }
    let (key, disp) = key.strip_suffix("_display").map_or((key, false), |k| (k, true)); let Some(k) = find(key) else { return 0 };
    if k == K::inst as usize { return if disp { 0 } else { put(b, n, &s.id.load(Relaxed).max(0).to_string()) }; }
    if k == K::view as usize { return if disp { 0 } else { put(b, n, &view(s).to_string()) }; }
    if k == K::wheel as usize { return if disp { put(b, n, "LIST") } else { put(b, n, &format!("{}", s.wheel.load(Relaxed) as f32 / 100.0)) }; }
    if disp { return put(b, n, &s.text(k)); } let v = s.m().get(k); put(b, n, &v.to_string())
}
extern "C" fn song(p: *mut c_void, ppq: f64, bpm: f64, playing: c_int, frames: c_int) { let s = me(p); s.report.store(6, Relaxed); s.song[0].store(ppq.to_bits(), Relaxed); s.song[1].store(bpm.to_bits(), Relaxed); s.playing.store(playing != 0, Relaxed); s.block.store(frames.max(1) as usize, Relaxed); }
extern "C" fn render(p: *mut c_void, out: *mut i16, n: c_int) {
    let s = me(p); let n = n as usize; let o = unsafe { std::slice::from_raw_parts_mut(out, n * 2) }; let port = unsafe { &mut *s.port.get() }; let (clock, block) = unsafe { &mut *s.clock.get() };
    if let Ok(mut g) = s.next.try_lock() { if let Some(x) = g.take() { if let Some(old) = std::mem::replace(port, x) { if let Ok(mut t) = s.trash.try_lock() { t.push(old); } } clock.reset(); } }
    let (gain, buf, sync) = { let m = s.m(); (m.own[K::vol as usize - OWN0] as f32 / 80.0, m.opt[1], m.opt[2] == 1) }; let gain = gain * gain * 1.41; let mut w = s.wpos.load(Relaxed); let mut fr = [[0f32; 2]; 256];
    if let Some(a) = port.as_mut() { a.set_host_pull(n); let fl = n + 320; if a.fill_floor() != fl { a.set_fill_floor(fl); } let want = 1024usize << buf; if a.fill_setting() != want { a.set_target_fill(want); } a.set_external_clock(sync); let at = a.consumed() + a.target_fill() as u64;
        if a.is_ready() { let mut q = s.midi.lock().unwrap_or_else(|e| e.into_inner()); let mut k = 0; for m in q.iter() { let l = if matches!(m[0] & 0xF0, 0xC0 | 0xD0) { 2 } else { 3 }; if !a.send_midi(at, &m[..l]) { break; } k += 1; } q.drain(..k); drop(q);
            if sync { let (ppq, bpm) = (f64::from_bits(s.song[0].load(Relaxed)), f64::from_bits(s.song[1].load(Relaxed))); let play = s.playing.load(Relaxed); block.clear(); clock.block(Transport { tempo: (bpm.is_finite() && bpm > 0.0).then_some(bpm), playing: play, pos_beats: (ppq >= 0.0).then_some(ppq) }, n as u32, 44_100.0, block); for m in block.as_slice() { a.send_midi(at + u64::from(m.offset), &m.bytes[..usize::from(m.len)]); } if ppq >= 0.0 && play { s.song[0].store((ppq + n as f64 * bpm / 60.0 / 44_100.0).to_bits(), Relaxed); } } } }
    let mut peak = 0f32; for c in o.chunks_mut(512) { let l = c.len() / 2; let f = &mut fr[..l]; if let Some(a) = port.as_mut().filter(|a| a.is_ready()) { a.pop_frames(f); } else { f.fill([0.0; 2]); } for (d, v) in c.chunks_exact_mut(2).zip(f.iter()) { let v = [v[0] * gain, v[1] * gain]; peak = peak.max(v[0].abs()).max(v[1].abs()); d[0] = (v[0].clamp(-1.0, 1.0) * 32767.0).round() as i16; d[1] = (v[1].clamp(-1.0, 1.0) * 32767.0).round() as i16; s.ring[(w % RING as u64) as usize].store(u64::from(v[0].to_bits()) | u64::from(v[1].to_bits()) << 32, Relaxed); w += 1; } }
    if peak > 0.95 { s.peak_led.store(now() as u64, Relaxed); } s.wpos.store(w, Release);
}
#[unsafe(no_mangle)] pub extern "C" fn mpc_engine_changed(p: *mut c_void, key: *mut c_char, len: c_int) -> c_int {
    let s = me(p); if s.report.load(Relaxed) <= 0 { return 0; } for k in 0..N { if s.changed[k].load(Relaxed) != 0 && AtomicU8::swap(&s.changed[k], 0, Relaxed) != 0 { s.report.fetch_sub(1, Relaxed); put(key, len, PRM[k].key); return 1; } } 0
}
