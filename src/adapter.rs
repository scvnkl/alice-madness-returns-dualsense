mod shared;
use shared::*;
use std::sync::atomic::Ordering::SeqCst;

// Alice imports just these two XInput 1.3 functions. Keep standard Xbox input
// available through the Windows XInput 9.1.0 API when AlicePad is idle.
#[link(
    name = "xinput9_1_0",
    kind = "raw-dylib",
    import_name_type = "undecorated"
)]
extern "system" {
    fn XInputGetState(index: u32, output: *mut State) -> u32;
    fn XInputSetState(index: u32, motors: *const u32) -> u32;
}
fn active() -> Option<(&'static Shared, State)> {
    let c = channel()?;
    let t = now();
    c.seen.store(t, SeqCst);
    Some((c, c.get(t)?))
}
#[no_mangle]
pub unsafe extern "system" fn AliceGetState(index: u32, out: *mut State) -> u32 {
    if out.is_null() {
        return 87;
    }
    if let Some((_, s)) = active() {
        if index != 0 {
            return 1167;
        }
        out.write_unaligned(s);
        return 0;
    }
    XInputGetState(index, out)
}
#[no_mangle]
pub unsafe extern "system" fn AliceSetState(index: u32, ptr: *const u32) -> u32 {
    if ptr.is_null() {
        return 87;
    }
    if let Some((c, _)) = active() {
        if index != 0 {
            return 1167;
        }
        c.motors.store(ptr.read_unaligned(), SeqCst);
        return 0;
    }
    XInputSetState(index, ptr)
}
