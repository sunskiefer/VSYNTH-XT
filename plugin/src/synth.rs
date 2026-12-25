//! The V-Synth XT's settings as the pages and MPC use them: how each is read from the live patch, and the message that changes it.
//! Addresses and ranges are those of Zerosize Audio's editor (crates/plugin/src/native_ui).
use crate::gen_::{K, N, PRM}; use vxt_engine::synth_state::*; use std::sync::OnceLock;

pub struct E { pub get: fn(&SynthState, usize) -> i32, pub set: fn(&mut SynthState, usize, i32) -> Vec<u8> }
fn o<const O: usize>(s: &SynthState, z: usize) -> &OscState { if O == 2 { &s.zones[z].osc2 } else { &s.zones[z].osc1 } }
fn om<const O: usize>(s: &mut SynthState, z: usize) -> &mut OscState { if O == 2 { &mut s.zones[z].osc2 } else { &mut s.zones[z].osc1 } }
const fn dd<const O: usize>() -> u8 { if O == 2 { 0x34 } else { 0 } } const fn det<const O: usize>() -> u8 { if O == 2 { 0x7D } else { 0x7A } } const fn lo<const O: usize>() -> u8 { if O == 2 { 8 } else { 0 } }
fn c<const C: usize>(s: &SynthState, z: usize) -> &CosmState { if C == 2 { &s.zones[z].cosm2 } else { &s.zones[z].cosm1 } }
fn cm<const C: usize>(s: &mut SynthState, z: usize) -> &mut CosmState { if C == 2 { &mut s.zones[z].cosm2 } else { &mut s.zones[z].cosm1 } }
macro_rules! e { ($g:expr, $s:expr) => { E { get: $g, set: $s } } }
fn osc<const O: usize>(n: &str) -> Option<E> {
    macro_rules! u { ($f:ident, $a:expr) => { e!(|s, z| o::<O>(s, z).$f as i32, |s, z, v| { om::<O>(s, z).$f = v as u8; dt1_u7(addr_zone(z as u8, $a), v as u8) }) } }
    macro_rules! b { ($f:ident, $a:expr) => { e!(|s, z| o::<O>(s, z).$f as i32, |s, z, v| { om::<O>(s, z).$f = v as i8; dt1_biased(addr_zone(z as u8, $a), v, 64) }) } }
    macro_rules! w { ($f:ident, $a:expr) => { e!(|s, z| i32::from(o::<O>(s, z).$f), |s, z, v| { om::<O>(s, z).$f = v != 0; dt1_u7(addr_zone(z as u8, $a), u8::from(v != 0)) }) } }
    macro_rules! env { ($f:ident, $a:expr, $m:ident) => { e!(|s, z| o::<O>(s, z).pitch_adsr.$f as i32, |s, z, v| { om::<O>(s, z).pitch_adsr.$f = v as u8; $m(addr_env(z as u8, dd::<O>() + $a), v as u8) }) } }
    Some(match n {
        "sw" => w!(sw, 0x11 + dd::<O>()), "type" => u!(osc_type, 0x12 + dd::<O>()), "ana" => u!(ana_wave, 0x1E + dd::<O>()), "pcm" => e!(|s, z| i32::from(o::<O>(s, z).wave_num), |s, z, v| { om::<O>(s, z).wave_num = v as u16; dt1_nib4_u16(addr_zone(z as u8, 0x28 + dd::<O>()), v as u16) }),
        "vari" => w!(vari_sw, 0x41 + dd::<O>()), "tempo" => w!(tempo_sync, 0x3D + dd::<O>()), "robot" => w!(robot, 0x3E + dd::<O>()),
        "coarse" => b!(coarse, 0x18 + dd::<O>()), "fine" => b!(fine, 0x19 + dd::<O>()), "pitch" => b!(pitch, 0x14 + dd::<O>()), "level" => u!(level, 0x1B + dd::<O>()), "pw" => b!(pw, 0x20 + dd::<O>()), "fat" => u!(fat, 0x24 + dd::<O>()), "impact" => u!(impact, 0x1F + dd::<O>()),
        "detune" => b!(detune, det::<O>()), "suboct" => u!(sub_oct, det::<O>() + 1), "sublvl" => u!(sub_lvl, det::<O>() + 2), "time" => b!(time, 0x34 + dd::<O>()), "formant" => b!(formant, 0x39 + dd::<O>()),
        "pitlfo" => b!(pitch_lfo, 0x16 + dd::<O>()), "pitenv" => b!(pitch_env, 0x17 + dd::<O>()), "pwlfo" => b!(pw_lfo, 0x22 + dd::<O>()), "pwenv" => b!(pw_env, 0x23 + dd::<O>()), "timelfo" => b!(time_lfo, 0x36 + dd::<O>()), "timeenv" => b!(time_env, 0x37 + dd::<O>()), "frmlfo" => b!(formant_lfo, 0x3B + dd::<O>()), "frmenv" => b!(formant_env, 0x3C + dd::<O>()),
        "rate" => e!(|s, z| i32::from(o::<O>(s, z).lfo.rate), |s, z, v| { om::<O>(s, z).lfo.rate = v as u8; dt1_nib2(addr_lfo(z as u8, lo::<O>() + 1), v as u8) }), "delay" => e!(|s, z| i32::from(o::<O>(s, z).lfo.delay), |s, z, v| { om::<O>(s, z).lfo.delay = v as u8; dt1_u7(addr_lfo(z as u8, lo::<O>() + 4), v as u8) }),
        "lfo" => e!(|s, z| i32::from(o::<O>(s, z).lfo.wave), |s, z, v| { om::<O>(s, z).lfo.wave = v as u8; dt1_u7(addr_lfo(z as u8, lo::<O>()), v as u8) }), "sync" => e!(|s, z| i32::from(o::<O>(s, z).lfo.key_sync), |s, z, v| { om::<O>(s, z).lfo.key_sync = v != 0; dt1_u7(addr_lfo(z as u8, lo::<O>() + 7), u8::from(v != 0)) }),
        "pa" => env!(attack, 0, dt1_nib2), "pd" => env!(decay, 2, dt1_nib2), "ps" => env!(sustain, 4, dt1_u7), "pr" => env!(release, 5, dt1_nib2), _ => return None,
    })
}
/// What the eight knobs of a COSM block turn, by its type: parameter, name, range (Zerosize Audio's list).
pub fn cosm_specs(t: u8) -> [(usize, &'static str, i32, i32); 8] {
    match t {
        10 | 11 => [(4, "CUTOFF", 0, 127), (1, "RES", 0, 127), (0, "MODE", 0, 5), (5, "KEY", -100, 100), (7, "ENV", -63, 63), (6, "LFO", -63, 63), (2, "R.LFO", -63, 63), (3, "R.ENV", -63, 63)],
        16 => [(0, "CUTOFF", 0, 127), (4, "RES", 0, 127), (2, "ENV", -63, 63), (3, "P4", -50, 63), (1, "P2", 0, 10), (5, "KEY", -100, 100), (6, "P7", 0, 127), (10, "LEVEL", 0, 127)],
        9 => [(1, "CUT 1", 0, 127), (2, "RES 1", 0, 127), (0, "MODE 1", 0, 5), (3, "ENV 1", -63, 63), (5, "CUT 2", 0, 127), (6, "RES 2", 0, 127), (4, "MODE 2", 0, 5), (7, "BAL", -63, 63)],
        1 => [(1, "DRIVE", 0, 127), (2, "TONE", 0, 127), (0, "TYPE", 0, 1), (3, "P4", 0, 127), (4, "P5", 0, 127), (5, "P6", 0, 127), (6, "P7", 0, 127), (7, "P8", 0, 127)],
        12 | 13 => [(0, "ATTACK", 0, 127), (1, "SUS", 0, 127), (2, "GAIN", 0, 127), (3, "LEVEL", 0, 127), (4, "P5", 0, 127), (5, "P6", 0, 127), (6, "P7", 0, 127), (7, "P8", 0, 127)],
        _ => [(0, "P1", 0, 127), (1, "P2", 0, 127), (2, "P3", 0, 127), (3, "P4", 0, 127), (4, "P5", 0, 127), (5, "P6", 0, 127), (6, "P7", 0, 127), (7, "P8", 0, 127)],
    }
}
/// What a COSM block starts with when its type is chosen: the synth keeps the old type's values, and some types are silent with those.
pub fn cosm_start(t: u8) -> [i16; 16] { let v: &[i16] = match t { 1 => &[1, 100, 100, 0, 0, 64], 2 => &[3, 127, 100, 0, 0, 127], 3 => &[1, 64, 72, 64, 127, 11], 4 => &[4, 64, 64, 0, 50, 64], 5 => &[1, 64, 0, 0, 0, 50], 6 => &[48, 64, 10, 0, 1, 0, 0, 0, 0, 20], 7 => &[64, 64, 10, 1, 0, 0, 0, 0, 32], 8 => &[3, 60, 20], 9 => &[0, 70, 10, 76, 0, 0, 79, 10, 68], 10 => &[0, 20, 0, 0, 90], 11 => &[0, 30, 0, 0, 0, 80], 12 => &[64, 64, 64, 0, 100], 13 => &[64, 0, 64, 64, 100], 14 => &[40, 0, 0, 0, 50], 15 => &[12, 4, 64, 0, 0, 0, 50], 16 => &[77, 4, 0, 45, 30, 25, 38, 0, 0, 0, 127], _ => &[] }; let mut o = [0; 16]; o[..v.len()].copy_from_slice(v); o }
/// The messages that give block `two` of a zone these sixteen values.
pub fn cosm_fill(s: &mut SynthState, z: usize, two: bool, v: [i16; 16]) -> Vec<Vec<u8>> { if two { cm::<2>(s, z).params = v; } else { cm::<1>(s, z).params = v; } v.iter().enumerate().map(|(i, x)| dt1_nib4_biased(addr_cosm(z as u8, two, 2 + i as u8 * 4), i32::from(*x))).collect() }
pub const TVF: [&str; 6] = ["LPF", "BPF", "HPF", "PKG", "LPF2", "LPF3"];
fn cparam<const C: usize, const I: usize>() -> E { e!(|s, z| { let c = c::<C>(s, z); i32::from(c.params[cosm_specs(c.cosm_type)[I].0]) }, |s, z, v| { let m = cm::<C>(s, z); let q = cosm_specs(m.cosm_type)[I]; let v = v.clamp(q.2, q.3); m.params[q.0] = v as i16; dt1_nib4_biased(addr_cosm(z as u8, C == 2, 2 + q.0 as u8 * 4), v) }) }
fn cosm<const C: usize>(n: &str) -> Option<E> {
    const fn eb<const C: usize>() -> u8 { if C == 2 { 0x82 } else { 0x68 } } const fn lb<const C: usize>() -> u8 { if C == 2 { 0x18 } else { 0x10 } }
    macro_rules! env { ($f:ident, $a:expr, $m:ident) => { e!(|s, z| c::<C>(s, z).env.$f as i32, |s, z, v| { cm::<C>(s, z).env.$f = v as u8; $m(addr_env(z as u8, eb::<C>() + $a), v as u8) }) } }
    macro_rules! lf { ($f:ident, $a:expr, $m:ident) => { e!(|s, z| c::<C>(s, z).lfo.$f as i32, |s, z, v| { cm::<C>(s, z).lfo.$f = v as u8; $m(addr_lfo(z as u8, lb::<C>() + $a), v as u8) }) } }
    Some(match n {
        "sw" => e!(|s, z| i32::from(c::<C>(s, z).sw), |s, z, v| { cm::<C>(s, z).sw = v != 0; dt1_u7(addr_cosm(z as u8, C == 2, 0), u8::from(v != 0)) }), "type" => e!(|s, z| i32::from(c::<C>(s, z).cosm_type), |s, z, v| { cm::<C>(s, z).cosm_type = v as u8; dt1_u7(addr_cosm(z as u8, C == 2, 1), v as u8) }),
        "p1" => cparam::<C, 0>(), "p2" => cparam::<C, 1>(), "p3" => cparam::<C, 2>(), "p4" => cparam::<C, 3>(), "p5" => cparam::<C, 4>(), "p6" => cparam::<C, 5>(), "p7" => cparam::<C, 6>(), "p8" => cparam::<C, 7>(),
        "a" => env!(attack, 0, dt1_nib2), "d" => env!(decay, 2, dt1_nib2), "s" => env!(sustain, 4, dt1_u7), "r" => env!(release, 5, dt1_nib2), "lfo" => lf!(wave, 0, dt1_u7), "rate" => lf!(rate, 1, dt1_nib2), "delay" => lf!(delay, 4, dt1_u7),
        "sync" => e!(|s, z| i32::from(c::<C>(s, z).lfo.key_sync), |s, z, v| { cm::<C>(s, z).lfo.key_sync = v != 0; dt1_u7(addr_lfo(z as u8, lb::<C>() + 7), u8::from(v != 0)) }), _ => return None,
    })
}
fn matrix<const I: usize>(n: &str) -> Option<E> {
    macro_rules! u { ($f:ident, $m:ident) => { e!(|s, _| i32::from(s.matrix[I].$f), |s, _, v| { s.matrix[I].$f = v as u8; dt1_u7(addr_patch_common(matrix_pid(I, MatrixField::$m)), v as u8) }) } } macro_rules! b { ($f:ident, $m:ident) => { e!(|s, _| i32::from(s.matrix[I].$f), |s, _, v| { s.matrix[I].$f = v as i8; dt1_biased(addr_patch_common(matrix_pid(I, MatrixField::$m)), v, 64) }) } }
    Some(match n { "src" => u!(source, Source), "d1" => u!(dest1, Dest1), "s1" => b!(sens1, Sens1), "d2" => u!(dest2, Dest2), "s2" => b!(sens2, Sens2), _ => return None })
}
fn mfxp<const I: usize>() -> E { e!(|s, _| i32::from(s.mfx_params[I]), |s, _, v| { s.mfx_params[I] = v as i16; dt1_nib4_biased([0x10, 0, 2, 4 + I as u8 * 4], v) }) } fn chop<const I: usize>() -> E { e!(|s, _| i32::from(s.cho_params[I]), |s, _, v| { s.cho_params[I] = v as i16; dt1_nib4_biased([0x10, 0, 4, 3 + I as u8 * 4], v) }) } fn revp<const I: usize>() -> E { e!(|s, _| i32::from(s.rev_params[I]), |s, _, v| { s.rev_params[I] = v as i16; dt1_nib4_biased([0x10, 0, 6, 2 + I as u8 * 4], v) }) }
fn one(k: &str) -> Option<E> {
    macro_rules! p { ($f:ident, $a:expr) => { e!(|s, _| i32::from(s.$f), |s, _, v| { s.$f = v as u8; dt1_u7($a, v as u8) }) } } macro_rules! pb { ($f:ident, $a:expr, $b:expr) => { e!(|s, _| i32::from(s.$f), |s, _, v| { s.$f = v as i8; dt1_biased($a, v, $b) }) } } macro_rules! pw { ($f:ident, $a:expr) => { e!(|s, _| i32::from(s.$f), |s, _, v| { s.$f = v != 0; dt1_u7($a, u8::from(v != 0)) }) } }
    macro_rules! z { ($f:ident, $a:expr) => { e!(|s, z| i32::from(s.zones[z].$f), |s, z, v| { s.zones[z].$f = v as u8; dt1_u7(addr_zone(z as u8, $a), v as u8) }) } } macro_rules! zw { ($f:ident, $a:expr) => { e!(|s, z| i32::from(s.zones[z].$f), |s, z, v| { s.zones[z].$f = v != 0; dt1_u7(addr_zone(z as u8, $a), u8::from(v != 0)) }) } }
    macro_rules! ze { ($f:ident, $a:expr, $m:ident) => { e!(|s, z| i32::from(s.zones[z].tva_env.$f), |s, z, v| { s.zones[z].tva_env.$f = v as u8; $m(addr_env(z as u8, 0x9C + $a), v as u8) }) } } macro_rules! zl { ($f:ident, $a:expr, $m:ident) => { e!(|s, z| i32::from(s.zones[z].tva_lfo.$f), |s, z, v| { s.zones[z].tva_lfo.$f = v as u8; $m(addr_lfo(z as u8, 0x20 + $a), v as u8) }) } }
    macro_rules! a { ($f:ident, $a:expr) => { e!(|s, _| i32::from(s.arp.$f), |s, _, v| { s.arp.$f = v as u8; dt1_u7(addr_arp_common($a), v as u8) }) } }
    const fn pc(a: u8) -> [u8; 4] { [0x10, 0, 0, a] }
    Some(match k {
        "struct" => z!(structure, 0), "modsw" => zw!(mod_sw, 1), "modtype" => z!(mod_type, 2), "modlvl" => z!(mod_orig_lvl, 3), "modatk" => z!(mod_atk, 4), "modrel" => z!(mod_rel, 5),
        "oct" => pb!(octave_shift, pc(0x0F), 4), "coarse" => pb!(coarse_tune, pc(0x0D), 64), "fine" => pb!(fine_tune, pc(0x0E), 64), "porta" => p!(porta_time, pc(0x15)), "bendup" => p!(bend_up, pc(0x1B)), "benddn" => p!(bend_down, pc(0x1C)), "poly" => p!(mono_poly, pc(0x10)), "legato" => pw!(legato, pc(0x11)), "portasw" => pw!(porta_sw, pc(0x12)), "arpsw" => pw!(arp_sw, addr_arp_common(3)), "arphold" => pw!(arp_hold, addr_arp_common(4)),
        "tempo" => e!(|s, _| i32::from(s.tempo_x10), |s, _, v| { s.tempo_x10 = v as u16; dt1_nib4_u16(pc(0x17), v as u16) }),
        "asw" => zw!(tva_sw, 6), "alevel" => z!(tva_level, 7), "apan" => z!(tva_pan, 0x0A), "aa" => ze!(attack, 0, dt1_nib2), "ad" => ze!(decay, 2, dt1_nib2), "as" => ze!(sustain, 4, dt1_u7), "ar" => ze!(release, 5, dt1_nib2), "amfx" => z!(mfx_send, 0x0D), "acho" => z!(cho_send, 0x0E), "arev" => z!(rev_send, 0x0F),
        "arate" => zl!(rate, 1, dt1_nib2), "adelay" => zl!(delay, 4, dt1_u7), "alfo" => zl!(wave, 0, dt1_u7), "alfod" => e!(|s, z| i32::from(s.zones[z].tva_lvl_lfo), |s, z, v| { s.zones[z].tva_lvl_lfo = v as i8; dt1_biased(addr_zone(z as u8, 9), v, 64) }), "async" => e!(|s, z| i32::from(s.zones[z].tva_lfo.key_sync), |s, z, v| { s.zones[z].tva_lfo.key_sync = v != 0; dt1_u7(addr_lfo(z as u8, 0x27), u8::from(v != 0)) }),
        "msw" => pw!(mfx_sw, pc(0x1D)), "mtype" => p!(mfx_type, [0x10, 0, 2, 0]), "mlevel" => p!(mfx_level, [0x10, 0, 2, 1]), "mcho" => p!(mfx_cho_send, [0x10, 0, 2, 2]), "mrev" => p!(mfx_rev_send, [0x10, 0, 2, 3]), "mp1" => mfxp::<0>(), "mp2" => mfxp::<1>(), "mp3" => mfxp::<2>(), "mp4" => mfxp::<3>(), "mp5" => mfxp::<4>(), "mp6" => mfxp::<5>(),
        "csw" => pw!(cho_sw, pc(0x1E)), "ctype" => p!(cho_type, [0x10, 0, 4, 0]), "clevel" => p!(cho_level, [0x10, 0, 4, 1]), "crev" => p!(cho_rev_send, [0x10, 0, 4, 2]), "cp1" => chop::<0>(), "cp2" => chop::<1>(), "cp3" => chop::<2>(), "cp4" => chop::<3>(),
        "rsw" => pw!(rev_sw, pc(0x1F)), "rtype" => p!(rev_type, [0x10, 0, 6, 0]), "rlevel" => p!(rev_level, [0x10, 0, 6, 1]), "rp1" => revp::<0>(), "rp2" => revp::<1>(), "rp3" => revp::<2>(), "rp4" => revp::<3>(), "rp5" => revp::<4>(),
        "motif" => a!(motif, 5), "adur" => a!(duration, 6), "ashuf" => a!(shuffle_rate, 7), "ares" => a!(shuffle_res, 8), "avelo" => a!(kbd_velo, 9), "agrid" => a!(grid, 0x0B), "aoct" => e!(|s, _| i32::from(s.arp.octave_range), |s, _, v| { s.arp.octave_range = v as i8; dt1_biased(addr_arp_common(0x0A), v, 64) }), "aend" => e!(|s, _| i32::from(s.arp.end_point) + 1, |s, _, v| { s.arp.end_point = (v - 1) as u8; dt1_u7(addr_arp_common(0x0C), (v - 1) as u8) }), _ => return None,
    })
}
fn entry(k: &str) -> Option<E> {
    if let Some(n) = k.strip_prefix("o1") { return osc::<1>(n); } if let Some(n) = k.strip_prefix("o2") { return osc::<2>(n); } if let Some(n) = k.strip_prefix("c1") { return cosm::<1>(n); } if let Some(n) = k.strip_prefix("c2") { return cosm::<2>(n); }
    if let Some(n) = k.strip_prefix('x') { let (i, n) = n.split_at(1); return match i { "1" => matrix::<0>(n), "2" => matrix::<1>(n), "3" => matrix::<2>(n), "4" => matrix::<3>(n), "5" => matrix::<4>(n), "6" => matrix::<5>(n), "7" => matrix::<6>(n), _ => matrix::<7>(n) }; } one(k)
}
/// The entry of parameter `k`, none for those that are not the patch's own.
pub fn at(k: usize) -> Option<&'static E> { static T: OnceLock<Vec<Option<E>>> = OnceLock::new(); T.get_or_init(|| PRM.iter().map(|p| entry(p.key)).collect())[k].as_ref() }
pub const FIRST: usize = K::o1sw as usize; pub const LAST: usize = K::avelo as usize;
pub fn key(k: &str) -> usize { PRM.iter().position(|p| p.key == k).unwrap() }
/// The parameter behind HOME's knob E1 to E8 (`i` 0..8), as Zerosize Audio's HOME has them: by the oscillator's and the filter's type.
pub fn home(s: &SynthState, z: usize, i: usize) -> (usize, &'static str) {
    let q = &s.zones[z]; match i { 0 | 2 => { let two = i == 2; let pcm = if two { q.osc2.osc_type } else { q.osc1.osc_type } == 1; let n = [[K::o1pw, K::o1time], [K::o2pw, K::o2time]][usize::from(two)][usize::from(pcm)] as usize; (n, if pcm { "TIME" } else { "PW" }) } 1 | 3 => { let two = i == 3; let pcm = if two { q.osc2.osc_type } else { q.osc1.osc_type } == 1; ([[K::o1fat, K::o1formant], [K::o2fat, K::o2formant]][usize::from(two)][usize::from(pcm)] as usize, if pcm { "FORMNT" } else { "FAT" }) }
        _ => { let two = i > 5; let j = i & 1; let t = if two { q.cosm2.cosm_type } else { q.cosm1.cosm_type }; ((if two { K::c2p1 } else { K::c1p1 }) as usize + j, cosm_specs(t)[j].1) } }
}
/// Real range of a parameter now (a COSM knob's depends on the block's type).
pub fn range(s: &SynthState, z: usize, k: usize) -> (i32, i32) { let (a, b) = (K::c1p1 as usize, K::c2p1 as usize); for (b0, t) in [(a, s.zones[z].cosm1.cosm_type), (b, s.zones[z].cosm2.cosm_type)] { if (b0..b0 + 8).contains(&k) { let q = cosm_specs(t)[k - b0]; return (q.2, q.3); } } (PRM[k].min, PRM[k].max) }
/// Zones that have keys: a patch uses the first ones, up to the split that reaches the top.
pub fn zones(s: &SynthState) -> usize { s.zone_splits.iter().position(|x| *x >= 127).map_or(16, |i| i + 1) }
pub fn name_msg(n: &str) -> Vec<u8> { let mut b = [32u8; 12]; for (d, c) in b.iter_mut().zip(n.bytes()) { *d = c.clamp(32, 126); } sysex_dt1([0x10, 0, 0, 0], &b) }
const _: () = assert!(N < 256);
