mod hid;
mod install;
mod pad;
mod shared;
use hid::Pad;
use pad::Mode;
use shared::*;
use std::io::{self, Write};
use std::ptr::null;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::thread::sleep;
use std::time::{Duration, Instant};
static STOP: AtomicBool = AtomicBool::new(false);
static DONE: AtomicBool = AtomicBool::new(false);
unsafe extern "system" fn stop(code: u32) -> i32 {
    STOP.store(true, SeqCst);
    if code >= 2 {
        for _ in 0..50 {
            if DONE.load(SeqCst) {
                break;
            }
            sleep(Duration::from_millis(20));
        }
    }
    1
}
#[link(name = "kernel32")]
extern "system" {
    fn SetConsoleCtrlHandler(cb: unsafe extern "system" fn(u32) -> i32, add: i32) -> i32;
    fn CreateMutexW(sa: usize, initial: i32, name: *const u16) -> isize;
    fn GetLastError() -> u32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> isize;
    fn QueryFullProcessImageNameW(h: isize, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
}
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> isize;
    fn GetWindowThreadProcessId(hwnd: isize, pid: *mut u32) -> u32;
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: isize,
        verb: *const u16,
        path: *const u16,
        args: *const u16,
        dir: *const u16,
        show: i32,
    ) -> isize;
}
fn foreground() -> bool {
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
        if pid == 0 {
            return false;
        }
        let h = OpenProcess(0x1000, 0, pid);
        if h == 0 {
            return false;
        }
        let mut name = [0u16; 1024];
        let mut len = name.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, name.as_mut_ptr(), &mut len);
        CloseHandle(h);
        ok != 0
            && String::from_utf16_lossy(&name[..len as usize])
                .to_ascii_lowercase()
                .ends_with("\\alicemadnessreturns.exe")
    }
}
fn launch() -> io::Result<()> {
    let uri: Vec<_> = "steam://rungameid/19680\0".encode_utf16().collect();
    if unsafe { ShellExecuteW(0, null(), uri.as_ptr(), null(), null(), 1) } <= 32 {
        return Err(io::Error::other(
            "Launch Alice from Steam. / Запустите игру из Steam вручную",
        ));
    }
    Ok(())
}
fn test_pad(seconds: u64, reset: bool) -> io::Result<()> {
    let mut p = Pad::open()?.ok_or_else(|| {
        io::Error::other(
            "DualSense не найден. Проверьте подключение и закройте DSX или DS4Windows.",
        )
    })?;
    println!("DualSense · {}", if p.bt { "Bluetooth" } else { "USB" });
    if reset {
        p.reset()?;
        println!("Курки сброшены.");
        return Ok(());
    }
    let (first, _, _) = p.read()?;
    println!(
        "Первый отчёт · L2 {}  R2 {}  стики ({}, {}) ({}, {})",
        first.lt, first.rt, first.lx, first.ly, first.rx, first.ry
    );
    let mut n = 0;
    for mode in [Mode::Pepper, Mode::Tea] {
        if STOP.load(SeqCst) {
            break;
        }
        p.send(mode, None)?;
        println!("{} · нажмите R2 и L2", mode.label());
        let start = Instant::now();
        let mut last = 0;
        let mut feedback = 255;
        while start.elapsed().as_secs() < seconds && !STOP.load(SeqCst) {
            let (s, _, f) = p.read()?;
            feedback = f;
            n += 1;
            let tick = start.elapsed().as_millis() / 250;
            if tick != last && seconds > 2 {
                last = tick;
                print!(
                    "\rL2 {:3}   R2 {:3}   кнопки {:04X}   L {:6} {:6}   R {:6} {:6}",
                    s.lt, s.rt, s.buttons, s.lx, s.ly, s.rx, s.ry
                );
                let _ = io::stdout().flush();
            }
        }
        println!("\nОтвет курков · {feedback:02X}");
    }
    p.reset()?;
    sleep(Duration::from_millis(80));
    for _ in 0..6 {
        p.read()?;
    }
    println!("После сброса · {:02X}", p.read()?.2);
    println!("Прочитано отчётов HID — {n}. Команда сброса отправлена.");
    Ok(())
}
fn play(start_game: bool) -> io::Result<()> {
    let c = channel().ok_or_else(|| io::Error::other("Не удалось открыть канал связи с игрой"))?;
    c.publish(None, now());
    c.seen.store(0, SeqCst);
    c.motors.store(0, SeqCst);

    println!("Waiting for Alice. Click the touchpad to change R2. Ctrl+C to exit.\nОжидаю Alice. Нажатие сенсорной панели меняет профиль R2. Ctrl+C завершает работу.");
    let mut device = None;
    let mut start_pending = start_game;
    let mut mode = Mode::Pepper;
    let mut was_touch = false;
    let mut previous = State::default();
    let mut last_refresh = Instant::now();
    let mut focused = false;
    let mut check = Instant::now();
    let mut active = false;
    let mut output = None;
    let mut native = false;
    let mut started = false;
    let mut last_focus = Instant::now();
    let mut waiting = false;
    while !STOP.load(SeqCst) {
        if check.elapsed() >= Duration::from_millis(60) {
            focused = foreground();
            if focused {
                last_focus = Instant::now();
                started = true
            }
            let seen = c.seen.load(SeqCst);
            let linked = seen != 0 && now().wrapping_sub(seen) < 1500;
            if linked != native {
                native = linked;
                if native {
                    println!("XInput connected. / Модуль XInput отвечает.")
                }
            }
            if started && !focused && !native && last_focus.elapsed().as_secs() >= 15 && seen != 0 {
                if !game_running() {
                    break;
                }
            }
            check = Instant::now();
        }
        if device.is_none() {
            match Pad::open() {
                Ok(Some(p)) => {
                    println!("DualSense · {}", if p.bt { "Bluetooth" } else { "USB" });
                    device = Some(p);
                    if start_pending {
                        if !game_running() {
                            launch()?;
                        }
                        start_pending = false;
                    }
                    waiting = false;
                }
                other => {
                    if !waiting {
                        println!("Connect DualSense via USB or press PS. / Ожидаю DualSense…");
                        if let Err(e) = other {
                            println!("{e}")
                        }
                        waiting = true
                    }
                    sleep(Duration::from_millis(600));
                    continue;
                }
            }
        }
        let p = device.as_mut().unwrap();
        let (mut s, touch, _) = match p.read() {
            Ok(v) => v,
            Err(e) => {
                c.publish(None, now());
                eprintln!("Связь потеряна · {e}");
                device = None;
                active = false;
                output = None;
                c.motors.store(0, SeqCst);
                sleep(Duration::from_millis(400));
                continue;
            }
        };
        if !focused {
            s = State::default()
        }
        s.packet = previous.packet;
        if s != previous {
            s.packet = s.packet.wrapping_add(1);
            previous = s
        }
        c.publish(Some(s), now());
        if focused && touch && !was_touch {
            mode = mode.next();
            println!("{}", mode.label())
        }
        was_touch = touch;
        if focused {
            if !active {
                println!("Alice активна · {}", mode.label());
                active = true
            }
            let motors = if native {
                Some(c.motors.load(SeqCst))
            } else {
                None
            };
            let desired = (mode, motors);
            if output != Some(desired) || last_refresh.elapsed().as_secs() >= 2 {
                if let Err(e) = p.send(mode, motors) {
                    if output != Some(desired) {
                        eprintln!("Не удалось передать эффект · {e}")
                    }
                }
                last_refresh = Instant::now();
                output = Some(desired);
            }
        } else if active {
            c.motors.store(0, SeqCst);
            if let Err(e) = p.reset() {
                eprintln!("Сброс · {e}")
            }
            active = false;
            output = None;
        }
    }
    c.publish(None, now());
    drop(device);
    Ok(())
}
#[repr(C)]
struct Entry {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    name: [u16; 260],
}
#[link(name = "kernel32")]
extern "system" {
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
    fn Process32FirstW(h: isize, e: *mut Entry) -> i32;
    fn Process32NextW(h: isize, e: *mut Entry) -> i32;
}
fn game_running() -> bool {
    unsafe {
        let h = CreateToolhelp32Snapshot(2, 0);
        if h == -1 {
            return true;
        }
        let mut e: Entry = std::mem::zeroed();
        e.size = size_of::<Entry>() as u32;
        let mut result = Process32FirstW(h, &mut e);
        while result != 0 {
            let n = e.name.iter().position(|v| *v == 0).unwrap_or(260);
            if String::from_utf16_lossy(&e.name[..n])
                .eq_ignore_ascii_case("AliceMadnessReturns.exe")
            {
                break;
            }
            result = Process32NextW(h, &mut e);
        }
        CloseHandle(h);
        result != 0
    }
}
fn run(cmd: &str) -> io::Result<()> {
    let name: Vec<_> = "Local\\AlicePad.19680.App\0".encode_utf16().collect();
    unsafe {
        let handle = CreateMutexW(0, 0, name.as_ptr());
        if handle == 0 || GetLastError() == 183 {
            return Err(io::Error::other(
                "AlicePad is already running or unavailable. / AlicePad уже запущен или недоступен",
            ));
        }
        SetConsoleCtrlHandler(stop, 1);
    }
    match cmd {
        "1" | "--play" => {
            install::prepare(game_running())?;
            play(true)
        }
        "--verify" => install::verify(),
        "--locate" => {
            println!("{}", install::locate()?.display());
            Ok(())
        }
        "2" | "--test" => test_pad(8, false),
        "3" | "--wait" => play(false),
        "4" | "--reset" => test_pad(0, true),
        "--probe" => test_pad(1, false),
        _ => Ok(()),
    }
}
fn main() {
    let arg = std::env::args().nth(1);
    let interactive = arg.is_none() || arg.as_deref() == Some("--menu");
    let mut cmd = arg.unwrap_or_else(|| "--play".into());
    let menu="AlicePad  ·  Steam\n\n  1  Play / Играть\n  2  Test triggers / Проверка курков\n  3  Attach only / Только подключиться к игре\n  4  Reset / Сброс курков\n  0  Exit / Выход";
    if cmd == "--help" {
        println!("{menu}\n--menu");
        return;
    }
    if cmd == "--menu" {
        println!("{menu}");
        cmd.clear();
        let _ = io::stdin().read_line(&mut cmd);
    }
    let result = run(cmd.trim());
    DONE.store(true, SeqCst);
    if let Err(ref err) = result {
        eprintln!("{err}")
    }
    if interactive && (result.is_err() || matches!(cmd.trim(), "2" | "4")) {
        println!("Press Enter to close. / Нажмите Enter для выхода.");
        let _ = io::stdin().read_line(&mut String::new());
    }
    if result.is_err() {
        std::process::exit(1)
    }
}
