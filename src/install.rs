use std::os::windows::ffi::OsStringExt;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const GAME: &str = "AliceMadnessReturns.exe";
const DLL: &str = "xinput1_3.dll";
const ADAPTER: &[u8] = include_bytes!("../dist/xinput1_3.dll");

#[link(name = "advapi32")]
extern "system" {
    fn RegGetValueW(
        key: isize,
        sub: *const u16,
        name: *const u16,
        flags: u32,
        kind: *mut u32,
        data: *mut u16,
        size: *mut u32,
    ) -> i32;
}
fn steam_root() -> Option<PathBuf> {
    let key: Vec<_> = "Software\\Valve\\Steam\0".encode_utf16().collect();
    let name: Vec<_> = "SteamPath\0".encode_utf16().collect();
    let mut buf = [0u16; 2048];
    let mut size = (buf.len() * 2) as u32;
    // HKCU, REG_SZ only. RegGetValueW takes the buffer size in bytes.
    let rc = unsafe {
        RegGetValueW(
            0x80000001u32 as isize,
            key.as_ptr(),
            name.as_ptr(),
            2,
            std::ptr::null_mut(),
            buf.as_mut_ptr(),
            &mut size,
        )
    };
    if rc != 0 {
        return None;
    }
    let end = buf.iter().position(|v| *v == 0)?;
    Some(std::ffi::OsString::from_wide(&buf[..end]).into())
}
fn libraries(vdf: &str) -> impl Iterator<Item = PathBuf> + '_ {
    vdf.lines().filter_map(|line| {
        let mut fields = line.split('"');
        let key = fields.nth(1)?;
        if !key.eq_ignore_ascii_case("path") {
            return None;
        }
        let root = PathBuf::from(fields.nth(1)?.replace("\\\\", "\\"));
        root.is_absolute().then_some(root)
    })
}
fn find_in(steam: &Path) -> Option<PathBuf> {
    let vdf = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")).unwrap_or_default();
    let found = std::iter::once(steam.to_path_buf())
        .chain(libraries(&vdf))
        .map(|root| root.join("steamapps/common/Alice Madness Returns/Binaries/Win32"))
        .find(|dir| dir.join(GAME).is_file());
    found
}
pub fn locate() -> io::Result<PathBuf> {
    if let Some(dir) = env::current_exe()?
        .parent()
        .filter(|d| d.join(GAME).is_file())
    {
        return Ok(dir.to_owned());
    }
    let default = env::var_os("ProgramFiles(x86)")
        .or_else(|| env::var_os("ProgramFiles"))
        .map(|p| PathBuf::from(p).join("Steam"));
    steam_root().into_iter().chain(default).filter(|p|p.is_absolute()).find_map(|p|find_in(&p))
        .ok_or_else(||io::Error::other("Move AlicePad.exe next to AliceMadnessReturns.exe in Binaries\\Win32 and retry.\nПереместите AlicePad.exe в Binaries\\Win32 рядом с AliceMadnessReturns.exe и запустите снова."))
}
fn matches_adapter(path: &Path) -> io::Result<bool> {
    if fs::metadata(path)?.len() != ADAPTER.len() as u64 {
        return Ok(false);
    }
    let mut existing = fs::read(path)?;
    if existing == ADAPTER {
        return Ok(true);
    }
    // The pre-release build has exactly two PE timestamps and one checksum
    // different from v1.0.0. Accept only that specific header and identical code.
    if existing.len() != 915968
        || existing[0x88..0x8c] != [0x81, 0xe8, 0x2e, 0x6b]
        || existing[0xd7c04..0xd7c08] != existing[0x88..0x8c]
        || existing[0xd8..0xda] != [0xbd, 0x9b]
    {
        return Ok(false);
    }
    for field in [0x88..0x8c, 0xd7c04..0xd7c08, 0xd8..0xda] {
        existing[field.clone()].copy_from_slice(&ADAPTER[field]);
    }
    Ok(existing == ADAPTER)
}
pub fn verify() -> io::Result<()> {
    let path = locate()?.join(DLL);
    println!("{}", path.display());
    if !matches_adapter(&path)? {
        return Err(io::Error::other("Different adapter / Другой адаптер"));
    }
    println!("AlicePad adapter OK");
    Ok(())
}
fn install(dir: &Path, running: bool) -> io::Result<bool> {
    if !dir.join(GAME).is_file() {
        return Err(io::Error::other("AliceMadnessReturns.exe missing"));
    }
    let path = dir.join(DLL);
    if path.try_exists()? {
        if matches_adapter(&path)? {
            return Ok(false);
        }
        return Err(io::Error::other(format!("Another adapter exists. File unchanged.\nУже есть другой адаптер. Файл оставлен без изменений.\n{}",path.display())));
    }
    if running {
        return Err(io::Error::other(
            "Close Alice for the first setup. / Закройте Alice для первой установки.",
        ));
    }
    // Stage alongside the target. A hard link publishes a complete file and
    // fails if another mod has created the destination in the meantime.
    let temp = dir.join(format!("AlicePad-{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&temp)?;
    let result = file.write_all(ADAPTER).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::hard_link(&temp, &path));
    let _ = fs::remove_file(temp);
    result.map(|_| true)
}
pub fn prepare(running: bool) -> io::Result<()> {
    let dir = locate()?;
    println!("{}", dir.display());
    if install(&dir, running)? {
        println!("Adapter installed. Disable Steam Input for Alice in Properties > Controller.\nАдаптер установлен. Отключите Steam Input для Alice в свойствах игры → Контроллер.");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn install_is_repeatable_and_preserves_other_mods() {
        let root = env::temp_dir().join(format!(
            "AlicePad-test-{}-{}",
            std::process::id(),
            crate::now()
        ));
        fs::create_dir(&root).unwrap();
        let other = root.join("Steam Library");
        let dir = other.join("steamapps/common/Alice Madness Returns/Binaries/Win32");
        fs::create_dir_all(&dir).unwrap();
        fs::create_dir(root.join("steamapps")).unwrap();
        fs::write(
            root.join("steamapps/libraryfolders.vdf"),
            format!(
                "\"path\"  \"{}\"",
                other.display().to_string().replace("\\", "\\\\")
            ),
        )
        .unwrap();
        assert!(find_in(&root).is_none());
        assert!(install(&dir, false).is_err());
        fs::write(dir.join(GAME), []).unwrap();
        assert_eq!(find_in(&root).unwrap(), dir);
        assert!(install(&dir, true).is_err());
        assert!(install(&dir, false).unwrap());
        assert!(!install(&dir, true).unwrap());
        fs::write(dir.join(DLL), b"other").unwrap();
        assert!(install(&dir, false).is_err());
        assert_eq!(fs::read(dir.join(DLL)).unwrap(), b"other");
        fs::remove_dir_all(root).unwrap();
    }
}
