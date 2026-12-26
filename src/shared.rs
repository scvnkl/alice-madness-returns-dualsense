#![allow(dead_code)]
use std::ffi::c_void;
use std::sync::atomic::{AtomicU32 as A, Ordering::SeqCst};
use std::sync::OnceLock;

#[derive(Default, Debug, PartialEq, Clone, Copy)]
#[repr(C)]
pub struct State {
    pub packet: u32,
    pub buttons: u16,
    pub lt: u8,
    pub rt: u8,
    pub lx: i16,
    pub ly: i16,
    pub rx: i16,
    pub ry: i16,
}
const _: () = assert!(size_of::<State>() == 16);
#[repr(C)]
#[derive(Default)]
pub struct Shared {
    sequence: A,
    words: [A; 4],
    tick: A,
    connected: A,
    pub motors: A,
    pub seen: A,
}
impl Shared {
    pub fn publish(&self, state: Option<State>, now: u32) {
        let w: [u32; 4] = unsafe { std::mem::transmute(state.unwrap_or_default()) };
        let start = self.sequence.load(SeqCst) | 1;
        self.sequence.store(start, SeqCst);
        for (dst, v) in self.words.iter().zip(w) {
            dst.store(v, SeqCst);
        }
        self.tick.store(now, SeqCst);
        self.connected.store(state.is_some() as u32, SeqCst);
        self.sequence.store(start.wrapping_add(1), SeqCst);
    }
    pub fn get(&self, now: u32) -> Option<State> {
        for _ in 0..16 {
            let seq = self.sequence.load(SeqCst);
            if seq & 1 != 0 {
                std::hint::spin_loop();
                continue;
            }
            let w: [u32; 4] = std::array::from_fn(|i| self.words[i].load(SeqCst));
            let stamp = self.tick.load(SeqCst);
            let alive = self.connected.load(SeqCst) != 0;
            if self.sequence.load(SeqCst) == seq {
                return (alive && now.wrapping_sub(stamp) as i32 <= 500)
                    .then(|| unsafe { std::mem::transmute::<[u32; 4], State>(w) });
            }
        }
        None
    }
}
#[link(name = "kernel32")]
extern "system" {
    pub fn GetTickCount() -> u32;
    fn CreateFileMappingW(
        h: isize,
        sa: *const c_void,
        mode: u32,
        high: u32,
        size: u32,
        name: *const u16,
    ) -> isize;
    fn MapViewOfFile(h: isize, flags: u32, high: u32, low: u32, bytes: usize) -> *mut c_void;
    pub fn CloseHandle(h: isize) -> i32;
}
pub fn now() -> u32 {
    unsafe { GetTickCount() }
}
pub fn channel() -> Option<&'static Shared> {
    static MAPPING: OnceLock<Option<&'static Shared>> = OnceLock::new();
    *MAPPING.get_or_init(|| unsafe {
        let name: Vec<_> = "Local\\AlicePad.19680.v1\0".encode_utf16().collect();
        let size = size_of::<Shared>();
        let h = CreateFileMappingW(-1, std::ptr::null(), 4, 0, size as u32, name.as_ptr());
        if h == 0 {
            return None;
        }
        let view = MapViewOfFile(h, 6, 0, 0, size);
        // Keep the handle as well as the view until exit. The named object must
        // still be discoverable when the game starts after the controller app.
        if view.is_null() {
            CloseHandle(h);
        }
        (view as *const Shared).as_ref()
    })
}
#[test]
fn shared_state_and_stale_disconnect() {
    let m = Shared::default();
    let s = State {
        packet: 15,
        buttons: 0xffff,
        lt: 128,
        ly: -237,
        ..Default::default()
    };
    m.publish(Some(s), u32::MAX - 100);
    assert_eq!(m.get(1), Some(s));
    assert_eq!(m.get(402), None);
    m.publish(None, 500);
    assert_eq!(m.get(500), None);
}
