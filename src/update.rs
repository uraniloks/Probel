use crate::{folder, wide, VERSION};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    ffi::c_void,
    fs,
    io::Write,
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Networking::WinHttp::*, Security::Cryptography::*, Storage::FileSystem::*,
};

const LIMIT: usize = 32 * 1024 * 1024;
const REPO: &str = "uraniloks/Probel";
type Result<T> = std::result::Result<T, &'static str>;
type Version = [u16; 3];
// Exiting must not interrupt the two renames that replace a running executable.
static CLOSING: std::sync::Mutex<bool> = std::sync::Mutex::new(false);
pub fn shutdown() {
    *CLOSING.lock().unwrap() = true;
}
fn version(s: &str) -> Option<Version> {
    let mut ver = [0; 3];
    let mut parts = s.split('.');
    for v in &mut ver {
        let p = parts.next()?;
        *v = p.parse().ok()?;
        if p != v.to_string() {
            return None;
        }
    }
    parts.next().is_none().then_some(ver)
}
pub fn enabled() -> bool {
    !folder().join("no-updates").exists()
}
pub fn toggle() -> std::io::Result<()> {
    let path = folder().join("no-updates");
    if enabled() {
        fs::write(path, [])
    } else {
        fs::remove_file(path)
    }
}
struct Handle(*mut c_void);
impl Handle {
    fn new(h: *mut c_void) -> Result<Self> {
        if h.is_null() {
            Err("Нет связи с GitHub")
        } else {
            Ok(Self(h))
        }
    }
}
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn fetch(mut url: String, limit: usize) -> Result<Vec<u8>> {
    unsafe {
        let s = Handle::new(WinHttpOpen(
            wide(&format!("Probel/{VERSION}")).as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(s.0, 10000, 15000, 20000, 20000);
        for _ in 0..5 {
            let (host, path) = url
                .strip_prefix("https://")
                .and_then(|u| u.split_once('/'))
                .ok_or("Недопустимый адрес")?;
            if !matches!(
                host,
                "api.github.com"
                    | "github.com"
                    | "release-assets.githubusercontent.com"
                    | "objects.githubusercontent.com"
            ) {
                return Err("Адрес вне GitHub");
            }
            let c = Handle::new(WinHttpConnect(s.0, wide(host).as_ptr(), 443, 0))?;
            let req = Handle::new(WinHttpOpenRequest(
                c.0,
                wide("GET").as_ptr(),
                wide(&format!("/{path}")).as_ptr(),
                null(),
                null(),
                null(),
                WINHTTP_FLAG_SECURE,
            ))?;
            let opt = WINHTTP_DISABLE_REDIRECTS;
            if WinHttpSetOption(
                req.0,
                WINHTTP_OPTION_DISABLE_FEATURE,
                (&opt as *const u32).cast(),
                4,
            ) == 0
                || WinHttpSendRequest(req.0, null(), 0, null(), 0, 0, 0) == 0
                || WinHttpReceiveResponse(req.0, null_mut()) == 0
            {
                return Err("Ошибка запроса GitHub");
            }
            let mut status = 0u32;
            if WinHttpQueryHeaders(
                req.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                null(),
                (&mut status as *mut u32).cast(),
                &mut 4,
                null_mut(),
            ) == 0
            {
                return Err("Нет ответа GitHub");
            }
            if (300..400).contains(&status) {
                let mut buf = [0u16; 8192];
                let mut len = 16384;
                if WinHttpQueryHeaders(
                    req.0,
                    WINHTTP_QUERY_LOCATION,
                    null(),
                    buf.as_mut_ptr().cast(),
                    &mut len,
                    null_mut(),
                ) == 0
                {
                    return Err("Не удалось получить ссылку");
                }
                url = String::from_utf16_lossy(&buf[..len as usize / 2]);
                continue;
            }
            if status != 200 {
                return Err("Релиз недоступен");
            }
            let mut data = Vec::new();
            let mut buf = [0u8; 32768];
            loop {
                let mut n = 0;
                if WinHttpReadData(req.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut n) == 0 {
                    return Err("Загрузка прервана");
                }
                if n == 0 {
                    return Ok(data);
                }
                if data.len() + n as usize > limit {
                    return Err("Превышен размер файла");
                }
                data.extend_from_slice(&buf[..n as usize])
            }
        }
        Err("Слишком много перенаправлений")
    }
}
fn verify(bytes: &[u8], sig: &[u8]) -> bool {
    if sig.len() != 384 || bytes.len() > LIMIT {
        return false;
    }
    let xml = include_str!("../release-public.xml");
    let part = |tag: &str| {
        STANDARD
            .decode(
                xml.split_once(&format!("<{tag}>"))
                    .unwrap()
                    .1
                    .split('<')
                    .next()
                    .unwrap(),
            )
            .unwrap()
    };
    let modulus = part("Modulus");
    let exponent = part("Exponent");
    let mut blob = Vec::new();
    for val in [
        BCRYPT_RSAPUBLIC_MAGIC,
        3072,
        exponent.len() as u32,
        modulus.len() as u32,
        0,
        0,
    ] {
        blob.extend(val.to_le_bytes())
    }
    blob.extend(exponent);
    blob.extend(modulus);
    let hash = Sha256::digest(bytes);
    unsafe {
        let mut alg = null_mut();
        let mut key = null_mut();
        if BCryptOpenAlgorithmProvider(&mut alg, BCRYPT_RSA_ALGORITHM, null(), 0) < 0 {
            return false;
        }
        let mut verified = false;
        if BCryptImportKeyPair(
            alg,
            null_mut(),
            BCRYPT_RSAPUBLIC_BLOB,
            &mut key,
            blob.as_ptr(),
            blob.len() as u32,
            0,
        ) >= 0
        {
            let pad = BCRYPT_PKCS1_PADDING_INFO {
                pszAlgId: BCRYPT_SHA256_ALGORITHM,
            };
            verified = BCryptVerifySignature(
                key,
                (&pad as *const BCRYPT_PKCS1_PADDING_INFO).cast(),
                hash.as_ptr(),
                32,
                sig.as_ptr(),
                sig.len() as u32,
                BCRYPT_PAD_PKCS1,
            ) == 0;
            BCryptDestroyKey(key);
        }
        BCryptCloseAlgorithmProvider(alg, 0);
        verified
    }
}
fn file_version(path: &Path) -> Option<Version> {
    unsafe {
        let path = wide(path.to_str()?);
        let size = GetFileVersionInfoSizeW(path.as_ptr(), null_mut());
        if size == 0 || size > 1024 * 1024 {
            return None;
        }
        let mut buf = vec![0u8; size as usize];
        if GetFileVersionInfoW(path.as_ptr(), 0, size, buf.as_mut_ptr().cast()) == 0 {
            return None;
        }
        let mut info = null_mut();
        let mut len = 0;
        if VerQueryValueW(
            buf.as_ptr().cast(),
            wide("\\").as_ptr(),
            &mut info,
            &mut len,
        ) == 0
            || len < size_of::<VS_FIXEDFILEINFO>() as u32
        {
            return None;
        }
        let v = info.cast::<VS_FIXEDFILEINFO>().read_unaligned();
        Some([
            (v.dwFileVersionMS >> 16) as u16,
            v.dwFileVersionMS as u16,
            (v.dwFileVersionLS >> 16) as u16,
        ])
    }
}
fn latest() -> Result<(Value, Version)> {
    let data = fetch(
        format!("https://api.github.com/repos/{REPO}/releases/latest"),
        1024 * 1024,
    )?;
    let r: Value = serde_json::from_slice(&data).map_err(|_| "Ошибка чтения релиза")?;
    if r["draft"] != false || r["prerelease"] != false {
        return Err("Нестабильная версия");
    }
    let v = r["tag_name"]
        .as_str()
        .and_then(|t| t.strip_prefix('v'))
        .and_then(version)
        .ok_or("Неверная версия")?;
    Ok((r, v))
}
fn asset(r: &Value, name: &str, limit: usize) -> Result<Vec<u8>> {
    let a = r["assets"]
        .as_array()
        .and_then(|list| {
            list.iter()
                .find(|e| e["name"] == name && e["state"] == "uploaded")
        })
        .ok_or("Файл релиза не найден")?;
    let tag = r["tag_name"].as_str().ok_or("Нет версии")?;
    let bytes = fetch(
        format!("https://github.com/{REPO}/releases/download/{tag}/{name}"),
        limit,
    )?;
    if a["size"].as_u64() != Some(bytes.len() as u64)
        || a["digest"] != format!("sha256:{:x}", Sha256::digest(&bytes))
    {
        return Err("Не совпадает SHA-256");
    }
    Ok(bytes)
}
fn install(path: &Path, data: &[u8], sig: &[u8], current: Version, next: Version) -> Result<()> {
    if !verify(data, sig) || next <= current {
        return Err("Проверка обновления не пройдена");
    }
    if !path
        .file_name()
        .unwrap_or_default()
        .eq_ignore_ascii_case("Probel.exe")
    {
        return Err("Сохраните имя Probel.exe");
    }
    let backup = path.with_extension("exe.previous");
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut out = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&tmp)
        .map_err(|_| "Папка недоступна для записи")?;
    let result = (|| {
        out.write_all(data)
            .and_then(|_| out.sync_all())
            .map_err(|_| "Не удалось сохранить файл")?;
        drop(out);
        if file_version(&tmp) != Some(next)
            || !verify(&fs::read(&tmp).map_err(|_| "Ошибка чтения")?, sig)
        {
            return Err("Проверка файла не пройдена");
        }
        if backup.exists() && file_version(&backup).is_none() {
            return Err("Файл резервной копии занят");
        }
        let closing = CLOSING.lock().unwrap();
        if *closing {
            return Err("Программа закрывается");
        }
        fs::rename(path, &backup).map_err(|_| "Закройте другие копии программы")?;
        if fs::rename(&tmp, path).is_err() {
            fs::rename(&backup, path)
                .map_err(|_| "Верните файлу Probel.exe.previous имя Probel.exe")?;
            return Err("Не удалось заменить файл");
        }
        Ok(())
    })();
    let _ = fs::remove_file(tmp);
    result
}
pub fn check(manual: bool) -> Result<bool> {
    let (r, v) = latest()?;
    if v <= version(VERSION).unwrap() {
        return Ok(false);
    }
    let sig = asset(&r, "Probel.exe.sig", 512)?;
    let bytes = asset(&r, "Probel.exe", LIMIT)?;
    if !manual && !enabled() {
        return Ok(false);
    }
    install(
        &std::env::current_exe().map_err(|_| "Нет пути программы")?,
        &bytes,
        &sig,
        version(VERSION).unwrap(),
        v,
    )?;
    Ok(true)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable() {
        assert!(version("2.0.0-beta").is_none());
        assert!(version("2.0.0.1").is_none());
        assert!(version("2.10.0") > version("2.9.9"));
    }
    #[test]
    #[ignore]
    fn signed() {
        let path = Path::new("dist/Probel.exe");
        let mut bytes = fs::read(path).unwrap();
        let sig = fs::read("dist/Probel.exe.sig").unwrap();
        assert_eq!(file_version(path), version(VERSION));
        assert!(verify(&bytes, &sig));
        let dir = std::env::temp_dir().join(format!("Probel-update-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let dst = dir.join("Probel.exe");
        let prev = dir.join("Probel.exe.previous");
        let v = version(VERSION).unwrap();
        fs::write(&dst, "old").unwrap();
        assert!(install(&dst, &bytes, &sig, v, v).is_err());
        assert!(install(&dst, &bytes, &sig, [1, 0, 0], [9, 0, 0]).is_err());
        assert_eq!(fs::read(&dst).unwrap(), b"old");
        install(&dst, &bytes, &sig, [1, 0, 0], v).unwrap();
        assert_eq!(fs::read(&prev).unwrap(), b"old");
        assert_eq!(file_version(&dst), Some(v));
        fs::remove_file(prev).unwrap();
        fs::remove_file(dst).unwrap();
        fs::remove_dir(dir).unwrap();
        bytes[10] ^= 1;
        assert!(!verify(&bytes, &sig));
    }
    #[test]
    #[ignore]
    fn online() {
        let (r, v) = latest().unwrap();
        let sig = asset(&r, "Probel.exe.sig", 512).unwrap();
        let bytes = asset(&r, "Probel.exe", LIMIT).unwrap();
        assert!(verify(&bytes, &sig));
        println!("Signed GitHub release {v:?}");
    }
}
