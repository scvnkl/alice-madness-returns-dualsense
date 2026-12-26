mod shared;
use shared::*;
use std::sync::atomic::Ordering::SeqCst;
fn main() {
    let c = channel().expect("AlicePad channel");
    for _ in 0..4 {
        let seen = c.seen.load(SeqCst);
        let t = now();
        let state = c.get(t);
        println!(
            "DualSense: {} | last XInput call: {} | packet: {:?}",
            state.is_some(),
            if seen == 0 {
                "none".to_owned()
            } else {
                format!("{} ms", t.wrapping_sub(seen))
            },
            state.map(|s| s.packet)
        );
        std::thread::sleep(std::time::Duration::from_millis(450))
    }
}
