use crate::{folder, monitor, startup, update, wide, VERSION};
use std::{
    process::Command,
    ptr::{null, null_mut},
    sync::{
        atomic::{AtomicBool, AtomicU32, Ordering::SeqCst},
        Mutex,
    },
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::*, Threading::*},
        UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
    },
};
const TRAY: u32 = WM_APP + 1;
const UPDATED: u32 = WM_APP + 2;
const CLASS: *const u16 = w!("Probel.Tray");
const TEST: *const u16 = w!("Probel.Test");
static TASKBAR: AtomicU32 = AtomicU32::new(0);
static PAUSE_KEY: AtomicBool = AtomicBool::new(false);
static UNDO_KEY: AtomicBool = AtomicBool::new(false);
static CHECKING: AtomicBool = AtomicBool::new(false);
static RESTART: AtomicBool = AtomicBool::new(false);
static RESULT: Mutex<Option<(bool, Result<bool, &'static str>)>> = Mutex::new(None);
fn paused() -> bool {
    monitor::PAUSED.load(SeqCst)
}
fn alert(s: &str) {
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(s).as_ptr(),
            w!("Пробел • RU + EN"),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}
unsafe fn icon() -> HICON {
    LoadIconW(GetModuleHandleW(null()), 1usize as _)
}
fn fill(buf: &mut [u16], s: &str) {
    let len = buf.len() - 1;
    for (a, c) in buf.iter_mut().take(len).zip(s.encode_utf16()) {
        *a = c
    }
}
unsafe fn notify(h: HWND, action: u32, s: &str) -> bool {
    let mut data = NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as _,
        hWnd: h,
        uID: 1,
        uFlags: NIF_ICON | NIF_TIP | NIF_MESSAGE,
        uCallbackMessage: TRAY,
        hIcon: if paused() {
            LoadIconW(null_mut(), IDI_INFORMATION)
        } else {
            icon()
        },
        ..Default::default()
    };
    fill(
        &mut data.szTip,
        if paused() {
            "Пробел • на паузе"
        } else {
            "Пробел • RU + EN"
        },
    );
    if !s.is_empty() {
        data.uFlags |= NIF_INFO;
        data.dwInfoFlags = NIIF_INFO;
        fill(&mut data.szInfoTitle, "Пробел");
        fill(&mut data.szInfo, s)
    }
    Shell_NotifyIconW(action, &data) != 0
}
unsafe fn pause(h: HWND) {
    notify(
        h,
        NIM_MODIFY,
        if monitor::pause() {
            "Автозамена на паузе"
        } else {
            "Автозамена включена"
        },
    );
}
fn undo_help() -> &'static str {
    if UNDO_KEY.load(SeqCst) {
        "Ctrl + Alt + Z вернёт исходное слово в течение 12 секунд."
    } else {
        "Горячая клавиша отмены занята другой программой."
    }
}
unsafe extern "system" fn test_proc(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        WM_SETFOCUS => {
            let e = GetDlgItem(h, 2);
            if !e.is_null() {
                SetFocus(e);
            }
            0
        }
        WM_DESTROY => {
            let f = SendMessageW(GetDlgItem(h, 2), WM_GETFONT, 0, 0);
            if f != 0 {
                DeleteObject(f as _);
            }
            0
        }
        _ => DefWindowProcW(h, m, a, b),
    }
}
pub(super) unsafe fn show_test() -> HWND {
    let mut h = FindWindowW(TEST, null());
    if h.is_null() {
        let x = (GetSystemMetrics(SM_CXSCREEN) - 570) / 2;
        let y = (GetSystemMetrics(SM_CYSCREEN) - 275) / 2;
        h = CreateWindowExW(
            0,
            TEST,
            w!("Проверка автозамены"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            570,
            275,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if h.is_null() {
            return h;
        }
        let msg = if paused() {
            "Программа на паузе. Включите её через меню в трее.".to_string()
        } else {
            format!(
                "Напишите првиет или hlelo и нажмите пробел.\r\n{}",
                undo_help()
            )
        };
        static RICH: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| unsafe {
            !LoadLibraryExW(w!("Msftedit.dll"), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32).is_null()
        });
        let class = if *RICH { w!("RICHEDIT50W") } else { w!("EDIT") };
        let font = CreateFontW(
            -18,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET as _,
            0,
            0,
            0,
            0,
            w!("Segoe UI"),
        );
        for (id, class, style, top, height, title) in [
            (1, w!("STATIC"), 0, 16, 58, msg.as_str()),
            (
                2,
                class,
                ES_MULTILINE as u32
                    | ES_AUTOVSCROLL as u32
                    | ES_WANTRETURN as u32
                    | WS_BORDER
                    | WS_VSCROLL,
                80,
                138,
                "",
            ),
        ] {
            let c = CreateWindowExW(
                0,
                class,
                wide(title).as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                16,
                top,
                522,
                height,
                h,
                id as _,
                GetModuleHandleW(null()),
                null(),
            );
            SendMessageW(c, WM_SETFONT, font as usize, 1);
        }
    }
    ShowWindow(h, SW_RESTORE);
    SetForegroundWindow(h);
    SetFocus(GetDlgItem(h, 2));
    h
}
fn check(h: HWND, manual: bool) {
    if RESTART.load(SeqCst) || (!manual && !update::enabled()) || CHECKING.swap(true, SeqCst) {
        return;
    }
    let handle = h as usize;
    std::thread::spawn(move || {
        let res = update::check(manual);
        *RESULT.lock().unwrap() = Some((manual, res));
        unsafe {
            PostMessageW(handle as HWND, UPDATED, 0, 0);
        }
    });
}
unsafe fn menu(h: HWND) {
    let m = CreatePopupMenu();
    if m.is_null() {
        return;
    }
    let item = |id, flags, label: &str| {
        AppendMenuW(m, flags, id, wide(label).as_ptr());
    };
    let checked = |on| if on { MF_CHECKED } else { 0 };
    item(0, MF_GRAYED, &format!("Пробел {VERSION}   •   RU + EN"));
    item(0, MF_SEPARATOR, "");
    item(
        0,
        MF_GRAYED,
        if paused() {
            "Автозамена на паузе"
        } else {
            monitor::status()
        },
    );
    let label = if paused() {
        "Продолжить"
    } else {
        "Пауза"
    };
    item(
        1,
        0,
        &format!(
            "{}{}",
            label,
            if PAUSE_KEY.load(SeqCst) {
                "\tCtrl + Alt + F8"
            } else {
                ""
            }
        ),
    );
    item(2, 0, "Проверить автозамену");
    item(3, 0, "Слова-исключения…");
    item(4, checked(startup::enabled()), "Автозапуск с Windows");
    item(5, checked(update::enabled()), "Автообновление");
    if RESTART.load(SeqCst) {
        item(0, MF_GRAYED, "Обновление готово")
    } else if CHECKING.load(SeqCst) {
        item(0, MF_GRAYED, "Проверяем обновления…")
    } else {
        item(6, 0, "Проверить обновления")
    }
    item(7, 0, "Как пользоваться");
    item(0, MF_SEPARATOR, "");
    item(8, 0, "Выход");
    let mut p = POINT::default();
    GetCursorPos(&mut p);
    SetForegroundWindow(h);
    let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, 0, h, null());
    DestroyMenu(m);
    PostMessageW(h, WM_NULL, 0, 0);
    match id{
 1=>pause(h),2=>{show_test();},
 3=>{if Command::new("notepad.exe").arg(folder().join("ignore.txt")).spawn().is_err(){alert("Не удалось открыть список исключений.")}},
 4=>if let Err(e)=startup::set(!startup::enabled()){alert(e)},
 5=>if update::toggle().is_err(){alert("Не удалось сохранить настройку.")},
 6=>check(h,true),
 7=>alert(&format!("Напишите слово по-русски или по-английски и нажмите пробел.\n{} Оставьте курсор после пробела.\n\nДля паузы дважды щёлкните по значку{}.\n\nВ списке исключений укажите по слову на строку и сохраните файл. Список обновится автоматически.\n\nПроверка текста идёт на ПК без истории ввода. Пробел пропускает поля с пометкой пароля, терминалы и некоторые редакторы кода. Перед вводом секретных данных включайте паузу.\n\nАвтообновление проверяет GitHub при запуске и каждые 6 часов. Его можно отключить в меню.",undo_help(),if PAUSE_KEY.load(SeqCst){" или нажмите Ctrl + Alt + F8"}else{""})),
 8=>PostQuitMessage(0),_=>{}
 }
}
unsafe extern "system" fn proc(h: HWND, m: u32, a: WPARAM, b: LPARAM) -> LRESULT {
    match m {
        TRAY => match b as u32 {
            WM_RBUTTONUP => menu(h),
            WM_LBUTTONDBLCLK => pause(h),
            _ => {}
        },
        WM_HOTKEY => match a {
            1 => pause(h),
            2 => monitor::queue(true),
            _ => {}
        },
        WM_TIMER if a == 1 => {
            SetTimer(h, 1, 21600000, None);
            check(h, false)
        }
        WM_TIMER if a == 2 => {
            if RESTART.load(SeqCst) && !paused() && FindWindowW(TEST, null()).is_null() {
                PostQuitMessage(1)
            }
        }
        WM_TIMER if a == 3 => {
            if notify(h, NIM_ADD, "") {
                KillTimer(h, 3);
            }
        }
        UPDATED => {
            let result = RESULT.lock().unwrap().take();
            if let Some((manual, res)) = result {
                CHECKING.store(false, SeqCst);
                match res {
                    Ok(true) => {
                        RESTART.store(true, SeqCst);
                        notify(h,NIM_MODIFY,"Обновление установлено. Пробел перезапустится после закрытия проверки и снятия паузы.");
                        SetTimer(h, 2, 2000, None);
                    }
                    Ok(false) if manual => {
                        notify(h, NIM_MODIFY, "Установлена последняя версия.");
                    }
                    Err(e) if manual => {
                        notify(h, NIM_MODIFY, e);
                    }
                    _ => {}
                }
            }
        }
        WM_CLOSE => PostQuitMessage(0),
        _ if m != 0 && m == TASKBAR.load(SeqCst) => {
            if !notify(h, NIM_ADD, "") {
                SetTimer(h, 3, 2000, None);
            }
        }
        _ => return DefWindowProcW(h, m, a, b),
    }
    0
}
pub(super) unsafe fn classes() {
    for (name, callback) in [
        (CLASS, proc as unsafe extern "system" fn(_, _, _, _) -> _),
        (TEST, test_proc),
    ] {
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(callback),
            hInstance: GetModuleHandleW(null()),
            hIcon: icon(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hbrBackground: (COLOR_BTNFACE + 1) as _,
            lpszClassName: name,
            ..Default::default()
        });
    }
}
unsafe fn run(silent: bool) -> bool {
    classes();
    TASKBAR.store(RegisterWindowMessageW(w!("TaskbarCreated")), SeqCst);
    let h = CreateWindowExW(
        0,
        CLASS,
        w!("Пробел"),
        0,
        0,
        0,
        0,
        0,
        null_mut(),
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if h.is_null() {
        alert("Не удалось создать окно программы.");
        return false;
    }
    let path = folder().join("ignore.txt");
    let _ = std::fs::create_dir_all(folder());
    let _ = std::fs::File::create_new(&path);
    monitor::start(path);
    let hook = SetWindowsHookExW(
        WH_KEYBOARD_LL,
        Some(monitor::hook),
        GetModuleHandleW(null()),
        0,
    );
    if hook.is_null() {
        alert("Не удалось включить автозамену.");
        return false;
    }
    let mods = MOD_CONTROL | MOD_ALT | MOD_NOREPEAT;
    PAUSE_KEY.store(RegisterHotKey(h, 1, mods, VK_F8 as u32) != 0, SeqCst);
    UNDO_KEY.store(RegisterHotKey(h, 2, mods, 90) != 0, SeqCst);
    if !notify(
        h,
        NIM_ADD,
        if silent {
            ""
        } else {
            "Введите првиет или hlelo и нажмите пробел. Меню открывается правой кнопкой."
        },
    ) {
        SetTimer(h, 3, 2000, None);
    }
    SetTimer(h, 1, 45000, None);
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    UnhookWindowsHookEx(hook);
    update::shutdown();
    UnregisterHotKey(h, 1);
    UnregisterHotKey(h, 2);
    notify(h, NIM_DELETE, "");
    DestroyWindow(h);
    msg.wParam == 1
}
pub fn main() {
    unsafe {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() {
            alert("Не удалось запустить COM.");
            return;
        }
        let silent = std::env::args_os().any(|a| a == "--startup");
        if std::env::args_os().any(|a| a == "--enable-startup") {
            if let Err(e) = startup::set(true) {
                alert(e)
            }
        }
        let lock = CreateMutexW(null(), 1, w!("Local\\Probel.RuEn.1"));
        if lock.is_null() || GetLastError() == ERROR_ALREADY_EXISTS {
            if !silent {
                alert("Пробел уже запущен. Ищите значок в трее возле часов.")
            }
            return;
        }
        let exe = std::env::current_exe().unwrap();
        let restart = run(silent);
        ReleaseMutex(lock);
        CloseHandle(lock);
        if restart && Command::new(&exe).arg("--startup").spawn().is_err() {
            alert("Откройте обновлённый Probel.exe вручную. Резервная копия сохранена рядом в Probel.exe.previous.")
        }
    }
}
