use super::*;
#[test]
fn regression() {
    let sp = spelling::Spelling::new();
    let mut failed = 0;
    for line in include_str!("../regression.txt").lines() {
        let (a, b) = line.split_once(':').unwrap();
        let res = sp
            .edit(&(a.to_string() + " "))
            .map(|(from, to)| format!("{}{}", &a[..a.len() + 1 - from.len()], to.trim_end()))
            .unwrap_or_else(|| a.to_string());
        if res != b {
            println!("{a} -> {res}, expected {b}");
            failed += 1
        }
    }
    assert_eq!(failed, 0)
}
use std::{
    fs,
    ptr::null_mut,
    thread,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::Threading::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};
fn score(sp: &spelling::Spelling, group: &str, words: &str) -> (usize, usize, usize) {
    let (mut ok, mut wrong, mut skip) = (0, 0, 0);
    for pair in words.split_whitespace() {
        let (a, b) = pair.split_once(':').unwrap_or((pair, pair));
        let out = sp.fix("", a).map(|p| p.1).unwrap_or_else(|| a.into());
        if out == b {
            ok += 1
        } else if out == a {
            skip += 1;
            if group == "english" {
                println!("missed: {a}")
            }
        } else {
            wrong += 1;
            if group.starts_with("chat") {
                println!("{a} -> {out}")
            }
        }
    }
    println!("{group}: {ok} right, {wrong} wrong, {skip} missed");
    (ok, wrong, skip)
}
#[test]
fn chat() {
    let sp = spelling::Spelling::new();
    for line in include_str!("../bench.txt").lines() {
        let (group, words) = line.split_once('|').unwrap();
        let result = score(&sp, group, words);
        assert_eq!(result.1, 0);
        assert!(result.2 <= usize::from(group == "english"));
    }
}
#[test]
fn context() {
    let mut sp = spelling::Spelling::new();
    for (a, b) in [
        ("перейди вк сообщени ", "перейди в сообщения "),
        ("ты получиил ", "ты получил "),
        ("вы получиил ", "вы получили "),
        ("првиет! ", "привет! "),
        ("че зап ", "че за "),
        ("да яне ", "да я не "),
    ] {
        let (from, to) = sp.edit(a).expect(a);
        assert_eq!(a.strip_suffix(&from).unwrap().to_string() + &to, b);
    }
    sp.exceptions("\u{feff}првиет\nhello");
    assert!(sp.edit("првиет ").is_none());
    assert!(sp.edit("hlelo ").is_none());
}
#[test]
#[ignore]
fn generated() {
    let sp = spelling::Spelling::new();
    for name in ["valid", "swap", "near", "omit", "repeat", "moved", "twice"] {
        let words = fs::read_to_string(format!("{name}.dat")).unwrap();
        score(&sp, name, &words);
    }
}
unsafe fn wait(ms: u64) {
    let t = Instant::now();
    while t.elapsed() < Duration::from_millis(ms) {
        let mut m = MSG::default();
        while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
        thread::sleep(Duration::from_millis(2));
    }
}
unsafe fn focus(win: HWND) {
    let fg = GetWindowThreadProcessId(GetForegroundWindow(), null_mut());
    let me = GetCurrentThreadId();
    let joined = AttachThreadInput(me, fg, 1);
    SetForegroundWindow(win);
    if joined != 0 {
        AttachThreadInput(me, fg, 0);
    }
}
unsafe fn start() -> HWND {
    windows::Win32::System::Com::CoInitializeEx(
        None,
        windows::Win32::System::Com::COINIT_APARTMENTTHREADED,
    )
    .ok()
    .unwrap();
    tray::classes();
    monitor::TEST_PID.store(
        std::process::id() as u64,
        std::sync::atomic::Ordering::SeqCst,
    );
    monitor::start(std::env::temp_dir().join("Probel-ui-test.ignore"));
    let h = tray::show_test();
    assert!(!h.is_null());
    focus(h);
    SetFocus(GetDlgItem(h, 2));
    wait(100);
    assert_eq!(GetForegroundWindow(), h);
    h
}
#[test]
#[ignore]
fn win32() {
    unsafe {
        let h = start();
        let e = GetDlgItem(h, 2);
        for (i, (a, b)) in [
            ("првиет ", "привет "),
            ("hlelo ", "hello "),
            ("перейди вк сообщени ", "перейди в сообщения "),
            ("блять ", "блять "),
            ("слуичлось ", "случилось "),
            ("пордаок ", "подарок "),
            ("в хорошеем ", "в хорошем "),
            ("мы хорошеем ", "мы хорошеем "),
            ("зимня резина! ", "зимняя резина! "),
            ("suist me ", "suits me "),
            ("првиет ", "првиет "),
        ]
        .into_iter()
        .enumerate()
        {
            if i == 10 {
                assert!(monitor::pause())
            }
            assert_eq!(GetForegroundWindow(), h);
            SetWindowTextW(e, wide(a).as_ptr());
            SendMessageW(e, 0xb1, usize::MAX, -1);
            let read = || {
                let mut buf = [0; 200];
                let n = GetWindowTextW(e, buf.as_mut_ptr(), 200);
                String::from_utf16_lossy(&buf[..n as usize])
            };
            // Exercise the same Space event path as a physical key, only in this test's field.
            let event = KBDLLHOOKSTRUCT {
                vkCode: VK_SPACE as u32,
                ..Default::default()
            };
            monitor::hook(
                0,
                WM_KEYDOWN as usize,
                &event as *const KBDLLHOOKSTRUCT as isize,
            );
            wait(if i == 0 { 550 } else { 200 });
            assert_eq!(read(), b, "{}", monitor::status());
            if a != b {
                monitor::queue(true);
                wait(180);
                assert_eq!(read(), a, "{}", monitor::status());
            }
        }
        DestroyWindow(h);
        memory("after UI+undo");
    }
}
#[test]
#[ignore]
fn electron() {
    unsafe {
        let log = "electron-test/test.log";
        let ready = format!("{log}.ready");
        fs::write(log, "").unwrap();
        let _ = fs::remove_file(&ready);
        let host = start();
        let exe =
            std::env::var("ELECTRON").unwrap_or_else(|_| "electron-test/dist/electron.exe".into());
        let mut app = std::process::Command::new(exe)
            .arg("electron-test/main.js")
            .spawn()
            .unwrap();
        monitor::TEST_PID.store(app.id() as u64, std::sync::atomic::Ordering::SeqCst);
        let mut index = 0;
        let mut step = 0;
        let started = Instant::now();
        while started.elapsed() < Duration::from_secs(26) {
            wait(5);
            let Ok(data) = fs::read_to_string(log) else {
                continue;
            };
            if let Some(line) = data.lines().nth(index) {
                index += 1;
                let mut pid = 0;
                if let Some(id) = line.strip_prefix("WINDOW ") {
                    let h = id.parse::<usize>().unwrap() as HWND;
                    GetWindowThreadProcessId(h, &mut pid);
                    assert_eq!(pid, app.id());
                    focus(h);
                    ShowWindow(host, SW_HIDE);
                    fs::write(&ready, "ready").unwrap();
                } else if line == "SPACE" {
                    GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
                    assert_eq!(pid, app.id());
                    monitor::queue(false);
                    step += 1;
                    fs::write(&ready, step.to_string()).unwrap();
                } else {
                    println!("{line}")
                }
            } else if let Some(status) = app.try_wait().unwrap() {
                assert_eq!(app.wait().unwrap(), status);
                assert!(status.success());
                assert!(data.contains("errors=0"));
                return;
            }
        }
        let _ = app.kill();
        let _ = app.wait();
        panic!("timeout");
    }
}

fn memory(label: &str) {
    unsafe {
        use windows_sys::Win32::System::ProcessStatus::*;
        let mut info = PROCESS_MEMORY_COUNTERS_EX2::default();
        let size = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
        info.cb = size;
        assert_ne!(
            K32GetProcessMemoryInfo(
                GetCurrentProcess(),
                (&mut info as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(),
                size
            ),
            0
        );
        let (active, total) = spelling::resident_pages();
        println!("{label}: {active}/{total} index pages");
        let mb = |v: usize| v as f64 / 1048576.;
        println!(
            "{label}: private WS {:.2} MiB, total WS {:.2} MiB, commit {:.2} MiB",
            mb(info.PrivateWorkingSetSize),
            mb(info.WorkingSetSize),
            mb(info.PrivateUsage)
        );
    }
}
#[test]
#[ignore]
fn workload() {
    let sp = spelling::Spelling::new();
    memory("init");
    for (i, pair) in include_str!("../bench.txt")
        .lines()
        .flat_map(|l| l.split_once('|').unwrap().1.split_whitespace())
        .enumerate()
    {
        let word = pair.split(':').next().unwrap();
        std::hint::black_box(sp.fix("", word));
        if i == 0 {
            memory("first word")
        }
    }
    memory("506 words");
    for name in ["valid", "swap", "near", "omit", "repeat", "moved", "twice"] {
        let words = fs::read_to_string(format!("{name}.dat")).unwrap();
        for pair in words.lines() {
            std::hint::black_box(sp.fix("", pair.split(':').next().unwrap()));
        }
    }
    memory("stress");
}

fn apply(sp: &spelling::Spelling, input: &str) -> String {
    let text = format!("{input} ");
    if let Some((from, to)) = sp.edit(&text) {
        format!(
            "{}{}",
            text.strip_suffix(&from).unwrap(),
            to.strip_suffix(' ').unwrap()
        )
    } else {
        input.to_owned()
    }
}

#[test]
fn ambiguity() {
    let sp = spelling::Spelling::new();
    let mut failed = 0;
    let mut total = 0;
    for line in include_str!("../context-tests.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let fields: Vec<_> = line.split('|').collect();
        let bare = fields[0].split_whitespace().next_back().unwrap();
        for (input, expected) in [(fields[0], fields[1]), (fields[2], fields[2]), (bare, bare)] {
            let got = apply(&sp, input);
            if got != expected {
                println!("{input} => {got}, expected {expected}");
                failed += 1
            }
        }
        total += 1;
    }
    assert_eq!(total, 28);
    assert_eq!(failed, 0);
}

#[test]
fn next_word() {
    let mut sp = spelling::Spelling::new();
    for (input, expected) in [
        ("зимня резина!", "зимняя резина!"),
        ("Зимня куртка", "Зимняя куртка"),
        ("suist me", "suits me"),
        ("это вязано с", "это связано с"),
        ("в Хорошеем", "в Хорошем"),
        ("мой отвеет", "мой ответ"),
        ("a short stoory", "a short story"),
        ("номер телефонна", "номер телефона"),
        ("меня зовут Анрей", "меня зовут Андрей"),
    ] {
        assert_eq!(apply(&sp, input), expected, "{input}");
    }
    for input in [
        "мы хорошеем",
        "мы хорошеем каждый",
        "платье вязано",
        "это вязано",
        "это вязано крючком",
        "трос в рыму",
        "зимня. резина",
        "зимня\nрезина",
        "зимня  резина",
        "ЗИМНЯ резина",
        "зимня резина123",
        "@зимня резина",
        "please. cloes",
        "we ravelled wool",
        "зимня хуёвая",
        "в хорошеем состоянии",
        "still unelated",
    ] {
        assert_eq!(apply(&sp, input), input);
    }
    for list in ["зимня", "зимняя", "резина"] {
        sp.exceptions(list);
        assert_eq!(apply(&sp, "зимня резина"), "зимня резина");
    }
    sp.exceptions("хорошем\nplease\ncloes");
    assert!(sp.edit("в хорошеем ").is_none());
    assert!(sp.edit("please cloes ").is_none());
}
