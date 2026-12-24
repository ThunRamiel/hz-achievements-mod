//! Checks the whole chain without the game running: maps the real exe as data (none of its code runs), fills the achievement
//! table the way the game does, loads HorizonMods' plugin loader, and lets that load this plugin.
//! `host <game exe> <xinput1_4.dll>`; APPDATA has to point at an empty folder.
use hz_achievements::game::{COUNT, ENTRY, LIST, TABLE, find, find_mapped};
use std::ffi::{CString, c_char, c_void};
use std::os::windows::ffi::OsStrExt;
use std::time::Duration;

unsafe extern "system" {
    fn LoadLibraryExW(name: *const u16, file: *mut c_void, flags: u32) -> usize;
    fn GetModuleHandleA(name: *const u8) -> usize;
    fn GetProcAddress(module: usize, name: *const u8) -> *mut c_void;
}
const DONT_RESOLVE_DLL_REFERENCES: u32 = 1;

fn load(p: &str, flags: u32) -> usize {
    let w: Vec<u16> = std::path::absolute(p).unwrap().as_os_str().encode_wide().chain([0]).collect();
    let h = unsafe { LoadLibraryExW(w.as_ptr(), std::ptr::null_mut(), flags) };
    assert!(h != 0, "{p}: {}", std::io::Error::last_os_error());
    h
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let tsv = std::path::PathBuf::from(std::env::var_os("APPDATA").unwrap()).join("HorizonMods").join("achievements.tsv");
    let kept = || std::fs::read_to_string(&tsv).unwrap_or_default().lines().count();
    assert_eq!(kept(), 0, "APPDATA is not empty");
    assert_eq!(find(), None, "found the game before it was there");
    let base = load(&a[1], DONT_RESOLVE_DLL_REFERENCES);
    assert_eq!((find(), find_mapped()), (Some(base), Some(base)));
    let put = |i: usize, at: usize, v: u32| unsafe { ((base + TABLE + i * ENTRY + at) as *mut u32).write_volatile(v) };
    load(&a[2], 0);
    std::thread::sleep(Duration::from_secs(2));
    // 100 percent in a table that is not whole yet has to be ignored
    put(3, 0x14, 100);
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(kept(), 0);
    for (i, (_, goal)) in LIST.iter().enumerate().take(COUNT) {
        put(i, 0x0c, i as u32);
        put(i, 0x1c, *goal);
    }
    put(14, 0x14, 99);
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(kept(), 1);
    put(14, 0x14, 100);
    std::thread::sleep(Duration::from_secs(2));
    assert_eq!(kept(), 2);

    let p = unsafe { GetProcAddress(GetModuleHandleA(c"hz_achievements.dll".as_ptr().cast()), c"hz_achievement_unlock".as_ptr().cast()) };
    assert!(!p.is_null(), "the function for mods is missing");
    let f: unsafe extern "C" fn(*const c_char, *const c_char, *const c_char, *const c_char) -> i32 = unsafe { std::mem::transmute(p) };
    let call = |m: &str, i: &str, t: &str| {
        let (m, i, t) = (CString::new(m).unwrap(), CString::new(i).unwrap(), CString::new(t).unwrap());
        unsafe { f(m.as_ptr(), i.as_ptr(), t.as_ptr(), c"".as_ptr()) }
    };
    assert_eq!(call("ann/pack", "first", "First"), 1);
    assert_eq!(call("ann/pack", "first", "First"), 0);
    assert_eq!(call("game", "1", "Fake"), -1);
    assert_eq!(call("ann/pack", "long", &"x".repeat(201)), -1);
    assert_eq!(unsafe { f(std::ptr::null(), c"a".as_ptr(), c"a".as_ptr(), c"".as_ptr()) }, -1);
    assert_eq!(kept(), 3);
    println!("OK");
}
