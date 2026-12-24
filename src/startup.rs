use crate::wide;
use std::{
    fs,
    path::{Path, PathBuf},
    ptr::null_mut,
};
use windows::{
    core::{Interface, PCWSTR},
    Win32::{
        System::Com::*,
        UI::Shell::{IShellLinkW, ShellLink},
    },
};
use windows_sys::Win32::UI::Shell::{SHGetFolderPathW, CSIDL_STARTUP};

fn location() -> Option<PathBuf> {
    let mut buf = [0; 260];
    if unsafe {
        SHGetFolderPathW(
            null_mut(),
            CSIDL_STARTUP as i32,
            null_mut(),
            0,
            buf.as_mut_ptr(),
        )
    } < 0
    {
        return None;
    }
    let path = string(&buf);
    (!path.is_empty()).then(|| PathBuf::from(path).join("Probel.lnk"))
}
fn string(s: &[u16]) -> String {
    String::from_utf16_lossy(s.split(|c| *c == 0).next().unwrap())
}
unsafe fn shortcut(path: &Path, create: bool) -> windows::core::Result<bool> {
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let file: IPersistFile = link.cast()?;
    let name = wide(&path.to_string_lossy());
    let exe = std::env::current_exe().unwrap();
    if create {
        link.SetPath(PCWSTR(wide(&exe.to_string_lossy()).as_ptr()))?;
        link.SetWorkingDirectory(PCWSTR(
            wide(&exe.parent().unwrap().to_string_lossy()).as_ptr(),
        ))?;
        link.SetArguments(PCWSTR(wide("--startup").as_ptr()))?;
        link.SetDescription(PCWSTR(wide("Пробел — автозамена RU + EN").as_ptr()))?;
        file.Save(PCWSTR(name.as_ptr()), true)?;
    } else {
        file.Load(PCWSTR(name.as_ptr()), STGM_READ)?
    }
    let mut target = [0; 1024];
    let mut args = [0; 256];
    link.GetPath(&mut target, null_mut(), 0)?;
    link.GetArguments(&mut args)?;
    Ok(
        string(&target).to_lowercase() == exe.to_string_lossy().to_lowercase()
            && string(&args) == "--startup",
    )
}
fn ours(path: &Path) -> bool {
    path.is_file() && unsafe { shortcut(path, false) }.unwrap_or(false)
}
pub fn enabled() -> bool {
    location().is_some_and(|p| ours(&p))
}
fn change(p: &Path, on: bool) -> Result<(), &'static str> {
    let error = "Не удалось изменить настройку автозапуска.";
    if p.exists() && !ours(p) {
        return Err("В автозагрузке уже есть другой Probel.lnk. Проверьте shell:startup.");
    }
    if on && !p.exists() {
        fs::create_dir_all(p.parent().unwrap()).map_err(|_| error)?;
        unsafe { shortcut(p, true) }.map_err(|_| error)?;
    } else if !on && p.exists() {
        fs::remove_file(p).map_err(|_| error)?;
    }
    if ours(p) == on {
        Ok(())
    } else {
        Err(error)
    }
}
pub fn set(on: bool) -> Result<(), &'static str> {
    change(&location().ok_or("Недоступна папка автозагрузки")?, on)
}
#[test]
fn roundtrip() {
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap();
        let p = std::env::temp_dir().join(format!("Probel-{}-test.lnk", std::process::id()));
        assert!(!p.exists());
        change(&p, true).unwrap();
        assert!(ours(&p));
        change(&p, false).unwrap();
        fs::write(&p, "test").unwrap();
        assert!(change(&p, false).is_err());
        assert!(p.exists());
        fs::remove_file(p).unwrap();
        CoUninitialize();
    }
}
