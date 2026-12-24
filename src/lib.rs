//! Records the achievements a player earns: the game's own, which it only ever reads from memory, and those other mods report
//! through `hz_achievement_unlock`. It changes nothing in the game and sends nothing anywhere.
#![cfg(windows)]
#![allow(non_snake_case, clippy::missing_safety_doc)]

pub mod game;
pub mod store;

use std::ffi::{CStr, c_char, c_void};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;
use store::{Store, Unlock};

const DLL_PROCESS_ATTACH: u32 = 1;
const LONGEST_TEXT: usize = 200;

fn store() -> Option<MutexGuard<'static, Store>> {
    static STORE: OnceLock<Option<Mutex<Store>>> = OnceLock::new();
    // Not beside the game: a reset takes `horizon/` away, and the achievements have to outlive that.
    let s = STORE.get_or_init(|| {
        let dir = PathBuf::from(std::env::var_os("APPDATA")?).join("HorizonMods");
        Store::open(&dir.join("achievements.tsv")).ok().map(Mutex::new)
    });
    s.as_ref().map(|m| m.lock().unwrap_or_else(|e| e.into_inner()))
}

unsafe fn text(p: *const c_char) -> Option<String> {
    if p.is_null() {
        return None;
    }
    let s = unsafe { CStr::from_ptr(p) }.to_str().ok()?;
    (s.len() <= LONGEST_TEXT).then(|| s.to_owned())
}

/// For other mods. `mod_id` is the pack's ident (`author/name`), `id` the achievement's own (both: a-z, 0-9, `-`, `_`, `/`, `.`).
/// All four are UTF-8, end in a zero byte and take at most 200 bytes.
/// Returns 1 when newly earned, 0 when the player already had it, -1 when an argument is wrong, -2 when it could not be saved.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hz_achievement_unlock(mod_id: *const c_char, id: *const c_char, title: *const c_char, description: *const c_char) -> i32 {
    let (Some(m), Some(i), Some(t), Some(d)) = (unsafe { (text(mod_id), text(id), text(title), text(description)) }) else { return -1 };
    // `game` is the name the game's own achievements are kept under
    if m == "game" {
        return -1;
    }
    let Some(mut s) = store() else { return -2 };
    match s.unlock(&m, &i, &t, &d) {
        Ok(Unlock::New) => 1,
        Ok(Unlock::Had) => 0,
        Ok(Unlock::Invalid) => -1,
        Err(_) => -2,
    }
}

fn log(file: &mut Option<std::fs::File>, line: &str) {
    if let Some(f) = file {
        let _ = writeln!(f, "{line}");
    }
}

fn watch() {
    let logs = std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("horizon").join("logs")));
    let mut out = logs.and_then(|d: PathBuf| open_log(&d));
    log(&mut out, concat!("hz_achievements ", env!("CARGO_PKG_VERSION")));
    let mut wait = 0;
    let base = loop {
        if let Some(b) = game::find() {
            break b;
        }
        if wait == 60 {
            log(&mut out, "this is not game build 1.0.2.1 (or its code is changed): the game's achievements are not read, other mods' still are");
            return;
        }
        wait += 1;
        std::thread::sleep(Duration::from_secs(5));
    };
    log(&mut out, &format!("game code found at {base:#x}"));
    let (mut status, mut save_failed) = (None, false);
    loop {
        let now = game::status(base);
        if status != Some(now) {
            log(&mut out, &format!("status: {now:?}"));
            status = Some(now);
        }
        for i in game::earned(base) {
            let (title, how) = game::LIST[i].0;
            let saved = store().map(|mut s| s.unlock("game", &i.to_string(), title, how));
            match saved {
                Some(Ok(Unlock::New)) => log(&mut out, &format!("earned: {title}")),
                Some(Ok(_)) => {}
                _ if !save_failed => {
                    save_failed = true;
                    log(&mut out, "cannot write achievements.tsv in %APPDATA%\\HorizonMods, trying again every second");
                }
                _ => {}
            }
        }
        std::thread::sleep(Duration::from_secs(1));
    }
}

fn open_log(dir: &Path) -> Option<std::fs::File> {
    std::fs::create_dir_all(dir).ok()?;
    std::fs::File::create(dir.join("achievements.log")).ok()
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(_module: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        std::thread::spawn(watch);
    }
    1
}
