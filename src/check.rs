mod shared;
use shared::*;
use std::sync::atomic::Ordering::SeqCst;
#[link(
    name = "xinput1_3",
    kind = "raw-dylib",
    import_name_type = "undecorated"
)]
extern "system" {
    #[link_ordinal(2)]
    fn XInputGetState(slot: u32, state: *mut State) -> u32;
    #[link_ordinal(3)]
    fn XInputSetState(slot: u32, motors: *const u32) -> u32;
}
fn main() {
    let c = channel().unwrap();
    assert!(c.get(now()).is_none(), "Close AlicePad before testing");
    let s = State {
        packet: 321,
        buttons: 0x1010,
        lx: -1200,
        rt: 199,
        ..Default::default()
    };
    let mut result = State::default();
    c.publish(Some(s), now());
    assert_eq!(c.get(now()), Some(s));
    let rumble = 0x456789ab;
    unsafe {
        let code = XInputGetState(0, &mut result);
        assert_ne!(
            c.seen.load(SeqCst),
            0,
            "XInput did not see the same mapping"
        );
        assert_eq!(code, 0);
        assert_eq!(s, result);
        assert_eq!(XInputGetState(1, &mut result), 1167);
        assert_eq!(XInputSetState(0, &rumble), 0);
        assert_eq!(c.motors.swap(0, SeqCst), rumble);
    }
    c.publish(None, now());
    println!("Passed: 32-bit XInput #2 and #3, analog input, exclusive player one and rumble.");
}
