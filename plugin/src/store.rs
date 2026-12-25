//! Preset banks and the OS zip on disk. Everything the user has is in `user/` of the plugin's data folder: `VSYNTHXT.zip` (Roland's own
//! download, as it is), `banks/<name>.zip` (plain zips of .p00 patch files, which the V-Synth XT reads too) and `export/`.
use vxt_engine::p00; use std::fs; use std::path::{Path, PathBuf}; use std::sync::{Arc, Mutex, MutexGuard, atomic::{AtomicU32, Ordering::*}};

/// A patch: its body as in a .p00 file and its name.
#[derive(Clone, PartialEq, Eq, Default)] pub struct Prog { pub b: Arc<Vec<u8>>, pub name: String }
impl Prog { pub fn plain() -> Self { lib().banks.first().and_then(|b| b.singles.last().cloned()).unwrap_or_default() } pub fn file(&self) -> Vec<u8> { let mut f = p00::HEADER.to_vec(); f.extend_from_slice(&self.b); f } }
#[derive(Clone, Default)] pub struct Bank { pub name: String, pub file: Option<PathBuf>, pub singles: Vec<Prog>, pub factory: bool }
#[derive(Default)] pub struct Lib { pub dir: PathBuf, pub banks: Vec<Arc<Bank>>, pub os: bool, pub ready: bool }
static LIB: Mutex<Option<Lib>> = Mutex::new(None);
/// Counts up when the OS changes: every instance starts again.
pub static OS_REV: AtomicU32 = AtomicU32::new(0);
pub const MINE: &str = "MY PRESETS"; pub const OURS: &str = "VXT"; pub const FACTORY: &str = "ROLAND FACTORY"; pub const FULL: usize = 512; pub const OSZIP: &str = "VSYNTHXT.zip";
static BUILTIN: &[u8] = include_bytes!("../../art/vxt-bank.zip");

pub struct LibG(MutexGuard<'static, Option<Lib>>);
impl std::ops::Deref for LibG { type Target = Lib; fn deref(&self) -> &Lib { self.0.as_ref().unwrap() } } impl std::ops::DerefMut for LibG { fn deref_mut(&mut self) -> &mut Lib { self.0.as_mut().unwrap() } }
pub fn lib() -> LibG { let mut g = LIB.lock().unwrap_or_else(|e| e.into_inner()); if g.is_none() { *g = Some(Lib::default()); } LibG(g) }

fn crc(d: &[u8]) -> u32 { let mut c = !0u32; for b in d { c ^= u32::from(*b); for _ in 0..8 { c = if c & 1 == 1 { c >> 1 ^ 0xEDB8_8320 } else { c >> 1 }; } } !c }
/// A bank as a zip of numbered .p00 files.
pub fn pack(v: &[Prog]) -> Vec<u8> {
    let (mut o, mut c, mut n) = (vec![], vec![], 0u16); for (i, q) in v.iter().enumerate().take(FULL) { let f = q.file(); let z = miniz_oxide::deflate::compress_to_vec(&f, 6); let name = format!("{:03} {}.p00", i + 1, clean_file(&q.name)); let at = o.len() as u32; let mut h = vec![]; for x in [20u16, 0, 8, 0, 0x21] { h.extend(x.to_le_bytes()); } for x in [crc(&f), z.len() as u32, f.len() as u32] { h.extend(x.to_le_bytes()); } h.extend((name.len() as u16).to_le_bytes()); h.extend([0, 0]);
        o.extend(b"PK\x03\x04"); o.extend(&h); o.extend(name.as_bytes()); o.extend(&z); c.extend(b"PK\x01\x02\x14\x00"); c.extend(&h); c.extend([0u8; 10]); c.extend(at.to_le_bytes()); c.extend(name.as_bytes()); n += 1; }
    let at = o.len() as u32; let l = c.len() as u32; o.extend(c); o.extend(b"PK\x05\x06\0\0\0\0"); o.extend(n.to_le_bytes()); o.extend(n.to_le_bytes()); o.extend(l.to_le_bytes()); o.extend(at.to_le_bytes()); o.extend([0, 0]); o
}
fn clean_file(s: &str) -> String { let t: String = s.chars().map(|c| if c.is_ascii_graphic() && !"/\\:*?\"<>|".contains(c) || c == ' ' { c } else { '_' }).collect(); let t = t.trim().to_string(); if t.is_empty() { "Patch".into() } else { t } }
fn write(p: &Path, d: &[u8]) -> Result<(), String> { if let Some(f) = p.parent() { fs::create_dir_all(f).map_err(|e| e.to_string())?; } let t = p.with_extension("new"); fs::write(&t, d).and_then(|()| fs::File::open(&t)?.sync_all()).and_then(|()| fs::rename(&t, p)).map_err(|e| e.to_string()) }
/// A .p00 file as a patch; the name is the file's, without its number.
fn patch(n: &str, d: &[u8]) -> Option<Prog> { let b = p00::parse_body(d).ok()?; let f = n.rsplit('/').next().unwrap_or(n); let f = f.rsplit_once('.').map_or(f, |x| x.0); let f = match f.split_once(' ') { Some((a, r)) if a.len() == 3 && a.bytes().all(|c| c.is_ascii_digit()) => r, _ => f }; Some(Prog { b: Arc::new(b), name: f.trim().chars().take(12).collect() }) }
fn patches(files: &[(String, Vec<u8>)]) -> Vec<Prog> { let mut v: Vec<(&String, Prog)> = files.iter().filter_map(|(n, d)| Some((n, patch(n, d)?))).collect(); v.sort_by(|a, b| a.0.cmp(b.0)); v.into_iter().map(|x| x.1).take(FULL).collect() }
/// The files in a zip (stored or deflated).
fn unzip(d: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    if !d.starts_with(b"PK\x03\x04") { return None; } let u16_ = |i: usize| d.get(i..i + 2).map(|b| usize::from(u16::from_le_bytes([b[0], b[1]]))); let u32_ = |i: usize| d.get(i..i + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize);
    let e = (0..=d.len().checked_sub(22)?).rev().take(66_000).find(|&i| d[i..].starts_with(b"PK\x05\x06"))?; let (n, mut c) = (u16_(e + 10)?, u32_(e + 16)?); let mut out = vec![];
    for _ in 0..n.min(4000) { if !d.get(c..)?.starts_with(b"PK\x01\x02") { break; } let (how, cs, us, nl, xl, kl, at) = (u16_(c + 10)?, u32_(c + 20)?, u32_(c + 24)?, u16_(c + 28)?, u16_(c + 30)?, u16_(c + 32)?, u32_(c + 42)?); let name = String::from_utf8_lossy(d.get(c + 46..c + 46 + nl)?).to_string(); c += 46 + nl + xl + kl;
        if name.ends_with('/') || name.contains("__MACOSX") || us > 48 << 20 { continue; } let s = at + 30 + u16_(at + 26)? + u16_(at + 28)?; let raw = d.get(s..s + cs)?; let v = match how { 0 => raw.to_vec(), 8 => match miniz_oxide::inflate::decompress_to_vec_with_limit(raw, 48 << 20) { Ok(v) => v, Err(_) => continue }, _ => continue }; out.push((name, v)); }
    Some(out)
}
fn clean(s: &str) -> String { let t: String = s.chars().map(|c| if c.is_ascii_alphanumeric() || " -".contains(c) { c } else { ' ' }).collect(); let t = t.split_whitespace().collect::<Vec<_>>().join(" "); if t.is_empty() { "BANK".into() } else { t.chars().take(24).collect::<String>().trim().into() } }
fn free_name(l: &Lib, n: &str) -> String { let mut k = 1; loop { let t = if k == 1 { n.to_string() } else { format!("{n} {k}") }; if !l.banks.iter().any(|b| b.name.eq_ignore_ascii_case(&t)) { return t; } k += 1; } }
fn save(l: &mut Lib, i: usize) -> Result<(), String> { let b = &l.banks[i]; let p = b.file.clone().unwrap_or_else(|| l.dir.join("banks").join(format!("{}.zip", b.name))); write(&p, &pack(&b.singles))?; Arc::make_mut(&mut l.banks[i]).file = Some(p); Ok(()) }
fn sort(l: &mut Lib) { l.banks[1..].sort_by_key(|b| (!b.factory, !b.name.starts_with(MINE), b.name.to_lowercase())); }
fn stem(n: &str) -> String { let f = n.rsplit('/').next().unwrap_or(n); let mut s = f; for _ in 0..3 { let l = s.to_lowercase(); if let Some(x) = [".zip", ".p00", ".prj"].iter().find(|x| l.ends_with(**x)) { s = &s[..s.len() - x.len()]; } else { break; } } s.to_string() }
pub const OURFILES: [&str; 6] = [OSZIP, "install-key", "README.txt", "vxt.log", "settings.txt", "imported.txt"];
fn is_os(f: &[(String, Vec<u8>)]) -> bool { f.iter().any(|(n, d)| n.to_lowercase().ends_with(".rom") && d.len() > 1 << 20) && f.iter().any(|(n, d)| n.to_lowercase().ends_with("diskimage.bin") && d.len() > 1 << 24) }
/// Reads everything once per process. Files dropped loose into `user/` are imported.
pub fn open(data: &Path) {
    let mut l = lib(); if l.ready { return; } l.ready = true; l.dir = data.join("user"); let dir = l.dir.clone(); let _ = fs::create_dir_all(dir.join("banks")); let _ = fs::create_dir_all(dir.join("cache"));
    l.banks.push(Arc::new(Bank { name: OURS.into(), singles: patches(&unzip(BUILTIN).unwrap_or_default()), ..Bank::default() }));
    let mut fs_: Vec<_> = fs::read_dir(dir.join("banks")).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "zip")).collect(); fs_.sort();
    for p in fs_ { let n = p.file_stem().unwrap_or_default().to_string_lossy().to_string(); if let Ok(d) = fs::read(&p) { let v = patches(&unzip(&d).unwrap_or_default()); if !v.is_empty() { l.banks.push(Arc::new(Bank { name: n, file: Some(p), singles: v, factory: false })); } } }
    sort(&mut l); l.os = dir.join(OSZIP).is_file(); drop(l);
    let mut loose: Vec<_> = fs::read_dir(&dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_file() && !OURFILES.contains(&p.file_name().unwrap_or_default().to_string_lossy().as_ref()) && !p.extension().is_some_and(|e| e == "img" || e == "new")).collect(); loose.sort();
    let had = fs::read_to_string(dir.join("imported.txt")).unwrap_or_default(); let mut now = had.clone();
    for p in loose { let key = format!("{}:{}", p.file_name().unwrap_or_default().to_string_lossy(), fs::metadata(&p).map_or(0, |m| m.len())); if had.lines().any(|x| x == key) { continue; } if import(&p).is_ok() { now += &key; now.push('\n'); } }
    if now != had { let _ = write(&dir.join("imported.txt"), now.as_bytes()); }
}
/// Takes whatever `p` holds: Roland's OS zip, a zip or project of patches, or one patch. Returns what to tell the user.
pub fn import(p: &Path) -> Result<String, String> {
    if fs::metadata(p).map_err(|e| e.to_string())?.len() > 96 << 20 { return Err("THE FILE IS TOO BIG".into()); }
    let d = fs::read(p).map_err(|e| e.to_string())?; let name = p.file_name().unwrap_or_default().to_string_lossy().to_string(); if d.starts_with(b"SIT!") || d.starts_with(b"StuffIt") { return Err("THIS IS THE MAC DOWNLOAD: GET THE PC ONE (.ZIP)".into()); }
    let zip = unzip(&d); let files = zip.clone().unwrap_or_else(|| vec![(name.clone(), d.clone())]);
    if zip.is_some() && is_os(&files) { let dir = lib().dir.clone(); write(&dir.join(OSZIP), &d)?; lib().os = true; OS_REV.fetch_add(1, SeqCst); return Ok("OS READY: THE FIRST START TAKES A FEW MINUTES".into()); }
    let v = patches(&files); match v.len() { 0 => Err("NOTHING FOR VXT IN THIS FILE".into()), 1 => { let (b, i) = add(&v[0])?; Ok(format!("{} IS NOW {b} {:03}", v[0].name, i + 1)) }
        n => { let mut l = lib(); let nm = free_name(&l, &clean(&stem(&name))); l.banks.push(Arc::new(Bank { name: nm.clone(), singles: v, ..Bank::default() })); let i = l.banks.len() - 1; save(&mut l, i)?; sort(&mut l); Ok(format!("{nm}: {n} PATCHES")) } }
}
/// Adds a patch to the user's own bank; a full one gets a successor. Returns the bank and slot.
pub fn add(w: &Prog) -> Result<(String, usize), String> {
    let mut l = lib(); let i = l.banks.iter().position(|b| b.name.starts_with(MINE) && b.singles.len() < FULL); let i = match i { Some(i) => i, None => { let n = free_name(&l, MINE); l.banks.push(Arc::new(Bank { name: n, ..Bank::default() })); l.banks.len() - 1 } };
    let b = Arc::make_mut(&mut l.banks[i]); b.singles.push(w.clone()); let r = (b.name.clone(), b.singles.len() - 1); save(&mut l, i)?; sort(&mut l); Ok(r)
}
pub fn replace(bank: &str, slot: usize, w: &Prog) -> Result<(), String> { let mut l = lib(); let i = l.banks.iter().position(|b| b.name == bank && b.file.is_some()).ok_or("THIS BANK CAN'T BE CHANGED")?; let b = Arc::make_mut(&mut l.banks[i]); *b.singles.get_mut(slot).ok_or("NO SUCH PRESET")? = w.clone(); save(&mut l, i) }
pub fn delete(bank: &str) -> Result<(), String> { let mut l = lib(); let i = l.banks.iter().position(|b| b.name == bank && b.file.is_some()).ok_or("THIS BANK STAYS")?; if let Some(f) = &l.banks[i].file { fs::remove_file(f).map_err(|e| e.to_string())?; } l.banks.remove(i); Ok(()) }
/// The 512 patches of the user's own OS. They are read from the running synth and never saved.
pub fn set_factory(v: Vec<Prog>) { let mut l = lib(); l.banks.retain(|b| !b.factory); l.banks.push(Arc::new(Bank { name: FACTORY.into(), file: None, singles: v, factory: true })); sort(&mut l); }
pub fn export_single(w: &Prog) -> Result<String, String> { let d = lib().dir.join("export"); let n = format!("001 {}.p00", clean_file(&w.name)); write(&d.join(&n), &w.file())?; Ok(format!("SAVED user/export/{n}")) }
pub fn export_bank(bank: &str) -> Result<String, String> { let b = self::bank(bank).ok_or("NO SUCH BANK")?; if b.factory { return Err("THE FACTORY PATCHES STAY ROLAND'S".into()); } let d = lib().dir.join("export"); write(&d.join(format!("{}.zip", clean(&b.name))), &pack(&b.singles))?; Ok(format!("SAVED user/export/{}.zip", clean(&b.name))) }
pub fn bank(name: &str) -> Option<Arc<Bank>> { lib().banks.iter().find(|b| b.name == name).cloned() }
pub fn setting(k: &str) -> Option<String> { let d = lib().dir.clone(); fs::read_to_string(d.join("settings.txt")).ok()?.lines().find_map(|l| l.strip_prefix(k)?.strip_prefix(' ').map(String::from)) }
pub fn set_setting(k: &str, v: &str) { let d = lib().dir.clone(); let t = fs::read_to_string(d.join("settings.txt")).unwrap_or_default(); let mut o: Vec<String> = t.lines().filter(|l| l.split(' ').next() != Some(k)).map(String::from).collect(); o.push(format!("{k} {v}")); let _ = write(&d.join("settings.txt"), (o.join("\n") + "\n").as_bytes()); }

/// Drives: the machine's own storage and whatever is plugged in.
pub fn drives() -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = vec![]; let mut seen = vec![]; let mut add = |n: &str, p: &str| { let Ok(r) = fs::canonicalize(p) else { return false }; if !r.is_dir() || seen.contains(&r) { return false; } seen.push(r); let mut l = n.to_string(); let mut k = 2; while out.iter().any(|x| x.0 == l) { l = format!("{n} {k}"); k += 1; } out.push((l, p.into())); true };
    if let Ok(e) = std::env::var("VXT_TEST_DRIVES") { add("INTERNAL", &e); return out; }
    let _ = add("INTERNAL", "/nvme") || add("INTERNAL", "/sdcard") || add("INTERNAL", "/media/az01-internal");
    for l in fs::read_to_string("/proc/mounts").unwrap_or_default().lines() { let f: Vec<_> = l.split(' ').collect(); if f.len() > 2 && ["vfat", "exfat", "ntfs", "ntfs3", "fuseblk", "ext4", "ext3", "ext2", "f2fs", "hfsplus"].contains(&f[2]) && ["/media", "/mnt", "/run/media", "/sdcard", "/storage", "/nvme"].iter().any(|a| f[1].starts_with(a)) { let p = f[1].replace("\\040", " "); let n = p.rsplit('/').next().unwrap_or("DRIVE").to_string(); add(&n, &p); } }
    out
}
