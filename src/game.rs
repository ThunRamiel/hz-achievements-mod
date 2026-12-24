//! Where build 1.0.2.1 keeps its achievements. Everything here only reads, through `ReadProcessMemory`, so that a wrong
//! address gives an error and not a crash.
use std::ffi::c_void;

const SETUP: usize = 0x5960ac0;
/// The start of the code that fills the achievement table. It holds the table's distance from itself, so finding these bytes
/// there proves both the build and the table's place.
const SETUP_CODE: [u8; 28] = [
    0x48, 0x83, 0xec, 0x28, 0x48, 0x8d, 0x0d, 0x5d, 0x35, 0x7d, 0x01, 0x31, 0xd2, 0x41, 0xb8, 0xe8, 0x03, 0x00, 0x00, 0x41, 0xb9, 0x01, 0x00, 0x00,
    0x00, 0xc7, 0x44, 0x24,
];
pub const TABLE: usize = 0x7134028;
pub const ENTRY: usize = 0x28;
pub const COUNT: usize = 55;

/// ((title, how), goal), in the table's order.
pub const LIST: [((&str, &str), u32); COUNT] = [
    (("Vice Got a Price!", "Earn every other achievement"), 1),
    (("Just Like Paradise", "Complete Gone Fishing"), 1),
    (("Paradise Lost", "Complete Chapter 1"), 1),
    (("T**s Ass Drug Money", "Complete Chapter 2"), 1),
    (("Vice City, Baby!", "Complete Chapter 3"), 1),
    (("Top Of The World, Ma", "Complete Chapter 4"), 1),
    (("You Gotta Know When to Get Off", "Complete the final mission"), 1),
    (("Trust", "Complete Breakfast Run"), 1),
    (("Break the Bank", "Complete The Cartel Heist"), 1),
    (("Family Matters", "Complete Child's Play"), 1),
    (("DWNFALL", "Complete Headliners"), 1),
    (("Hi-Jacked", "Complete VCIA Takedown"), 1),
    (("Snow Storm", "Complete Operation Savage Glory"), 1),
    (("A Long Road", "Reach 100% completion"), 100),
    (("Cunning Stunts", "Complete 250 stunts"), 250),
    (("Master of None", "Try every type of activity"), 9),
    (("The Shootist", "Win gold in every shooting range challenge"), 42),
    (("Top Fun", "Win a drone race at every location"), 14),
    (("Earn Cash, Not Kudos", "Win 20 different races"), 20),
    (("Baited My Tackle", "Beat Cal in a fishing challenge"), 1),
    (("Stick Fiddler", "Complete an arcade game"), 1),
    (("Road to Rehabilitation", "Complete Andy's final mission"), 1),
    (("This Was No Boat Accident", "Complete Kenton's final mission"), 1),
    (("The Lone Rider", "Complete Billy's final mission"), 1),
    (("Strangers & Freaks", "Complete 8 strangers' missions"), 8),
    (("Supply & Demand", "Complete Randy's final mission"), 1),
    (("Spin On This!", "Complete Tyrone's final mission"), 1),
    (("Positive Mental Attitude", "Meditate at every spot"), 18),
    (("Fair Game", "Hunt a unique animal for Bret"), 1),
    (("Don't Touch My Deck", "Complete 3 collectible card sets"), 3),
    (("You WAiNKer!", "Use WAiNK at 100 locations"), 100),
    (("One Last Thing", "Complete 50 challenges"), 50),
    (("Hot Together", "Escape a 4-star wanted level with your partner"), 1),
    (("Retail Therapy", "Rob shops back to back with your partner"), 1),
    (("Whip It Good", "Discover 100 vehicles"), 100),
    (("Gunslinger", "Take down 5 enemies in one Combat Focus"), 1),
    (("Catch Me If You Can", "Make an unscheduled departure at VCIA"), 1),
    (("Challenging Tank", "Hidden"), 1),
    (("Sneakthief", "Rob a jewelry store undetected"), 1),
    (("Maximum Withdrawal", "Rob 5 bank vaults and escape"), 5),
    (("A Classic Blitz Play", "Rob an armored truck and escape"), 1),
    (("The Goodtime State", "Explore all of Leonida"), 52),
    (("Pest Control", "Rob an illegal operation of every gang"), 9),
    (("In The Beginning...", "Hidden"), 1),
    (("Capital Offense", "Hidden"), 1),
    (("Let's Go Bowling", "Hidden"), 1),
    (("Personal Best", "Hidden"), 1),
    (("Actions Speak Louder", "Hidden"), 500),
    (("Bad Luck, I Guess", "Hidden"), 1),
    (("The Truth Is Out There", "Hidden"), 1),
    (("Ten Pin", "Hidden"), 1),
    (("Dime on the Dollar", "Launder $250,000 of marked bills"), 250_000),
    (("Treat Yo Self", "Spend $100,000 in shops"), 100_000),
    (("Little Boxes", "Buy every garage"), 8),
    (("On the Spot", "Register 10 vehicles in the Scooter Bros app"), 10),
];

#[repr(C)]
struct Region {
    base: usize,
    allocation: usize,
    protect0: u32,
    partition: u32,
    size: usize,
    state: u32,
    protect: u32,
    kind: u32,
    pad: u32,
}

unsafe extern "system" {
    fn GetModuleHandleW(name: *const u16) -> usize;
    fn GetCurrentProcess() -> *mut c_void;
    fn ReadProcessMemory(process: *mut c_void, at: usize, into: *mut u8, len: usize, read: *mut usize) -> i32;
    fn VirtualQuery(at: usize, out: *mut Region, len: usize) -> usize;
}

fn read<const N: usize>(at: usize) -> Option<[u8; N]> {
    let (mut buf, mut n) = ([0u8; N], 0);
    let ok = unsafe { ReadProcessMemory(GetCurrentProcess(), at, buf.as_mut_ptr(), N, &mut n) };
    (ok != 0 && n == N).then_some(buf)
}

fn u32_at(at: usize) -> Option<u32> {
    read(at).map(u32::from_le_bytes)
}

fn is_game(base: usize) -> bool {
    base != 0 && base.checked_add(SETUP).and_then(read) == Some(SETUP_CODE)
}

/// Where the game's exe sits in this process. A port may run it as its main program, load it as a library or map it by hand.
pub fn find() -> Option<usize> {
    let name: Vec<u16> = "game_scarlett_master.exe\0".encode_utf16().collect();
    let modules = unsafe { [GetModuleHandleW(std::ptr::null()), GetModuleHandleW(name.as_ptr())] };
    modules.into_iter().chain([0x1_4000_0000]).find(|b| is_game(*b)).or_else(find_mapped)
}

/// Goes over every piece of memory this process has.
pub fn find_mapped() -> Option<usize> {
    let mut at = 0;
    loop {
        let mut r = Region { base: 0, allocation: 0, protect0: 0, partition: 0, size: 0, state: 0, protect: 0, kind: 0, pad: 0 };
        if unsafe { VirtualQuery(at, &mut r, size_of::<Region>()) } == 0 {
            return None;
        }
        if r.allocation == r.base && is_game(r.base) {
            return Some(r.base);
        }
        at = r.base.checked_add(r.size.max(0x1000))?;
    }
}

/// What the game says about its own tracking, for the log. `player_ready` false means the game itself records nothing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Status {
    pub table_filled: bool,
    pub player_ready: bool,
    pub stage: u32,
}

pub fn status(base: usize) -> Status {
    let ready = || {
        let user = u32_at(base + 0x6c31b50).filter(|u| *u < 4)? as usize;
        let ([on], [flags]) = (read::<1>(base + 0x98489c0)?, read::<1>(base + 0x98483fc + user * 0x150)?);
        Some(on != 0 && flags & 2 != 0)
    };
    Status { table_filled: table(base).is_some(), player_ready: ready().unwrap_or(false), stage: u32_at(base + 0x7efff30).unwrap_or(0) }
}

/// The table, once the game has filled it in. Every number and goal has to be the expected one.
fn table(base: usize) -> Option<[u8; COUNT * ENTRY]> {
    let t = read::<{ COUNT * ENTRY }>(base + TABLE)?;
    (0..COUNT).all(|i| field(&t, i, 0x0c) == i as u32 && field(&t, i, 0x1c) == LIST[i].1).then_some(t)
}

fn field(t: &[u8], i: usize, at: usize) -> u32 {
    let o = i * ENTRY + at;
    u32::from_le_bytes([t[o], t[o + 1], t[o + 2], t[o + 3]])
}

/// The places in `LIST` of the achievements at 100 percent.
pub fn earned(base: usize) -> Vec<usize> {
    table(base).map_or(vec![], |t| (0..COUNT).filter(|i| field(&t, *i, 0x14) == 100).collect())
}
