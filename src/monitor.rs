use crate::spelling::Spelling;
use std::{
    path::PathBuf,
    ptr::null_mut,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering::SeqCst},
        mpsc, Mutex, OnceLock,
    },
    thread,
    time::{Duration, Instant},
};
use windows::Win32::{
    System::{Com::*, Variant::*},
    UI::Accessibility::*,
};
use windows_sys::Win32::{
    Foundation::*,
    System::Threading::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

#[cfg(test)]
pub static TEST_PID: AtomicU64 = AtomicU64::new(0);
pub static PAUSED: AtomicBool = AtomicBool::new(false);
static SEQ: AtomicU64 = AtomicU64::new(0);
static EDIT: AtomicU64 = AtomicU64::new(0);
static STATUS: Mutex<&'static str> = Mutex::new("Жду первого пробела");
static TX: OnceLock<mpsc::Sender<Request>> = OnceLock::new();
struct Request {
    win: usize,
    seq: u64,
    undo: bool,
    tick: Instant,
}
struct Last {
    win: usize,
    el: IUIAutomationElement,
    from: String,
    to: String,
    edit: u64,
    tick: Instant,
}
pub fn status() -> &'static str {
    *STATUS.lock().unwrap()
}
fn set(s: &'static str) {
    *STATUS.lock().unwrap() = s
}
fn down(k: i32) -> bool {
    unsafe { GetAsyncKeyState(k) < 0 }
}
fn busy() -> bool {
    [16, 17, 18, 91, 92, 1, 2].into_iter().any(down)
}
fn foreground() -> usize {
    unsafe { GetForegroundWindow() as usize }
}
fn pid(win: usize) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(win as HWND, &mut p) };
    p
}
fn allowed(p: u32) -> bool {
    unsafe {
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, p);
        if h.is_null() {
            return false;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(h);
        if ok == 0 {
            return false;
        }
        let full = String::from_utf16_lossy(&buf[..len as usize]).to_lowercase();
        let name = full
            .rsplit('\\')
            .next()
            .unwrap_or("")
            .trim_end_matches(".exe");
        !name.starts_with("keepass")
            && !matches!(
                name,
                "" | "cmd"
                    | "powershell"
                    | "pwsh"
                    | "windowsterminal"
                    | "conhost"
                    | "wezterm-gui"
                    | "mintty"
                    | "alacritty"
                    | "putty"
                    | "code"
                    | "code - insiders"
                    | "devenv"
                    | "idea64"
                    | "rider64"
                    | "cursor"
                    | "bitwarden"
                    | "1password"
                    | "credentialuibroker"
                    | "mstsc"
                    | "logonui"
                    | "windowsterminalpreview"
                    | "wt"
                    | "passwordsafe"
                    | "wezterm"
                    | "vmconnect"
                    | "rustdesk"
                    | "anydesk"
                    | "teamviewer"
            )
    }
}
impl Request {
    fn current(&self) -> bool {
        !PAUSED.load(SeqCst)
            && self.seq == SEQ.load(SeqCst)
            && foreground() == self.win
            && self.tick.elapsed() < Duration::from_millis(if self.undo { 1600 } else { 300 })
    }
}
pub fn pause() -> bool {
    let paused = !PAUSED.fetch_xor(true, SeqCst);
    SEQ.fetch_add(1, SeqCst);
    EDIT.fetch_add(1, SeqCst);
    set("Жду пробела");
    paused
}
pub fn queue(undo: bool) {
    if PAUSED.load(SeqCst) {
        return;
    }
    let win = foreground();
    if win == 0 {
        return;
    }
    #[cfg(test)]
    if pid(win) != TEST_PID.load(SeqCst) as u32 {
        return;
    }
    let req = Request {
        win,
        seq: SEQ.fetch_add(1, SeqCst) + 1,
        undo,
        tick: Instant::now(),
    };
    set("Ввод продолжился до проверки");
    if let Some(tx) = TX.get() {
        let _ = tx.send(req);
    }
}
// No text capture in the hook. A new physical key cancels pending edits.
pub unsafe extern "system" fn hook(code: i32, msg: WPARAM, data: LPARAM) -> LRESULT {
    if code >= 0 && !PAUSED.load(SeqCst) && matches!(msg as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let event = &*(data as *const KBDLLHOOKSTRUCT);
        if event.flags & LLKHF_INJECTED == 0 {
            SEQ.fetch_add(1, SeqCst);
            let vk = event.vkCode;
            if !(matches!(vk, 17 | 18 | 162..=165) || vk == 90 && down(17) && down(18)) {
                EDIT.fetch_add(1, SeqCst);
            }
            if vk == 32 && !busy() {
                queue(false)
            }
        }
    }
    CallNextHookEx(null_mut(), code, msg, data)
}
struct Reader {
    ui: IUIAutomation,
    cache: IUIAutomationCacheRequest,
}
struct Field {
    el: IUIAutomationElement,
    tp: IUIAutomationTextPattern,
    strict: bool,
}
impl Reader {
    unsafe fn new() -> windows::core::Result<Self> {
        let ui: IUIAutomation = CoCreateInstance(&CUIAutomation8, None, CLSCTX_INPROC_SERVER)?;
        let cache = ui.CreateCacheRequest()?;
        for prop in [
            UIA_ProcessIdPropertyId,
            UIA_IsPasswordPropertyId,
            UIA_IsEnabledPropertyId,
            UIA_HasKeyboardFocusPropertyId,
            UIA_ControlTypePropertyId,
            UIA_ValueIsReadOnlyPropertyId,
        ] {
            cache.AddProperty(prop)?
        }
        cache.AddPattern(UIA_TextPatternId)?;
        Ok(Self { ui, cache })
    }
    unsafe fn field(&self, p: u32) -> Option<Field> {
        let el = self.ui.GetFocusedElementBuildCache(&self.cache).ok()?;
        if el.CachedProcessId().ok()? as u32 != p
            || el.CachedIsPassword().ok()?.as_bool()
            || !el.CachedIsEnabled().ok()?.as_bool()
            || !el.CachedHasKeyboardFocus().ok()?.as_bool()
        {
            return None;
        }
        let kind = el.CachedControlType().ok()?;
        let strict = kind == UIA_GroupControlTypeId;
        if !strict && kind != UIA_EditControlTypeId && kind != UIA_DocumentControlTypeId {
            return None;
        }
        let ro = el
            .GetCachedPropertyValueEx(UIA_ValueIsReadOnlyPropertyId, true)
            .ok()?;
        if VariantToBooleanWithDefault(&ro, false).as_bool() {
            return None;
        }
        let tp = el
            .GetCachedPatternAs(UIA_TextPatternId)
            .or_else(|_| el.GetCurrentPatternAs(UIA_TextPatternId))
            .ok()?;
        Some(Field { el, tp, strict })
    }
    unsafe fn same(&self, a: &IUIAutomationElement, b: &IUIAutomationElement) -> bool {
        self.ui.CompareElements(a, b).is_ok_and(|v| v.as_bool())
    }
    unsafe fn handle(
        &self,
        r: Request,
        spelling: &Spelling,
        last: &mut Option<Last>,
    ) -> Option<()> {
        if r.undo {
            while r.current() && (busy() || down(90)) {
                thread::sleep(Duration::from_millis(8))
            }
        }
        if !r.current() || busy() {
            return None;
        }
        set("Поле недоступно");
        let p = pid(r.win);
        if !allowed(p) {
            set("Приложение в исключениях");
            return None;
        }
        let mut field = match self.field(p) {
            Some(f) => f,
            None => {
                if r.undo {
                    return None;
                }
                let mut field = None;
                for delay in [25, 40, 60] {
                    thread::sleep(Duration::from_millis(delay));
                    if !r.current() {
                        return None;
                    }
                    field = self.field(p);
                    if field.is_some() {
                        break;
                    }
                }
                field?
            }
        };
        set("Нет доступа к позиции курсора");
        if !r.current() {
            return None;
        }
        let mut text = field.read();
        for delay in [18, 32] {
            if r.undo || text.as_ref().is_some_and(|s| s.ends_with([' ', '\u{a0}'])) {
                break;
            }
            thread::sleep(Duration::from_millis(delay));
            if !r.current() {
                return None;
            }
            let next = self.field(p)?;
            if !self.same(&field.el, &next.el) {
                return None;
            }
            field = next;
            text = field.read();
        }
        let text = text?;
        let (from, to) = if r.undo {
            set("Нет замены для отмены");
            let prev = last.as_ref()?;
            if prev.edit != EDIT.load(SeqCst)
                || prev.win != r.win
                || prev.tick.elapsed() > Duration::from_secs(12)
                || !self.same(&field.el, &prev.el)
                || !text.replace('\u{a0}', " ").ends_with(&prev.to)
            {
                return None;
            }
            (prev.to.clone(), prev.from.clone())
        } else {
            set("Слово проверено, без замены");
            spelling.edit(&text)?
        };
        set("Изменился ввод или фокус");
        let keys = replacement(&from, &to);
        if !r.current() {
            return None;
        }
        let now = self.field(p)?;
        if !self.same(&field.el, &now.el) || now.read()? != text || busy() || !r.current() {
            return None;
        }
        let edit = EDIT.load(SeqCst);
        if SendInput(keys.len() as u32, keys.as_ptr(), size_of::<INPUT>() as i32)
            != keys.len() as u32
        {
            set("Windows отклонила замену");
            return None;
        }
        *last = if r.undo {
            None
        } else {
            Some(Last {
                win: r.win,
                el: now.el,
                from,
                to,
                edit,
                tick: Instant::now(),
            })
        };
        set(if r.undo {
            "Замена отменена"
        } else {
            "Замена выполнена"
        });
        Some(())
    }
}
impl Field {
    unsafe fn read(&self) -> Option<String> {
        let sel = self.tp.GetSelection().ok()?;
        if sel.Length().ok()? != 1 {
            return None;
        }
        let r = sel.GetElement(0).ok()?;
        let ro = r.GetAttributeValue(UIA_IsReadOnlyAttributeId).ok()?;
        if VariantToBooleanWithDefault(&ro, self.strict).as_bool() {
            return None;
        }
        let a = TextPatternRangeEndpoint_Start;
        let b = TextPatternRangeEndpoint_End;
        if r.CompareEndpoints(a, &r, b).ok()? != 0 {
            return None;
        }
        let next = r.Clone().ok()?;
        next.MoveEndpointByUnit(b, TextUnit_Character, 1).ok()?;
        if next
            .GetText(2)
            .ok()?
            .to_string()
            .chars()
            .next()
            .is_some_and(|c| !c.is_whitespace())
        {
            return None;
        }
        r.MoveEndpointByUnit(a, TextUnit_Character, -32).ok()?;
        let s = r.GetText(65).ok()?;
        if s.len() > 64 {
            return None;
        }
        Some(s.to_string())
    }
}
fn replacement(from: &str, to: &str) -> Vec<INPUT> {
    let prefix = from
        .chars()
        .zip(to.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let mut out = Vec::new();
    let mut key = |vk, scan, flags| {
        for state in [0, KEYEVENTF_KEYUP] {
            let mut v = INPUT {
                r#type: INPUT_KEYBOARD,
                ..Default::default()
            };
            v.Anonymous.ki = KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags | state,
                ..Default::default()
            };
            out.push(v);
        }
    };
    for _ in from.chars().skip(prefix) {
        key(VK_BACK, 0, 0)
    }
    for scan in to.encode_utf16().skip(prefix) {
        key(0, scan, KEYEVENTF_UNICODE)
    }
    out
}
pub fn start(path: PathBuf) {
    let (tx, rx) = mpsc::channel::<Request>();
    TX.set(tx).ok().unwrap();
    thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
            set("Не удалось запустить UI Automation");
            return;
        }
        let mut last: Option<Last> = None;
        let mut reader = None;
        let mut sp = Spelling::new();
        let mut modified = None;
        loop {
            let stamp = path.metadata().ok().and_then(|m| m.modified().ok());
            if modified != stamp {
                if let Ok(data) = std::fs::read_to_string(&path) {
                    sp.exceptions(&data);
                    modified = stamp
                } else if stamp.is_none() {
                    sp.exceptions("");
                    modified = None
                }
            }
            let req = rx.recv_timeout(Duration::from_millis(1200));
            if last.as_ref().is_some_and(|l| {
                l.tick.elapsed() > Duration::from_secs(12) || l.edit != EDIT.load(SeqCst)
            }) {
                last = None
            }
            match req {
                Ok(r) if r.current() => {
                    if reader.is_none() {
                        reader = Reader::new().ok()
                    }
                    if let Some(ui) = reader.as_ref() {
                        ui.handle(r, &sp, &mut last);
                    }
                }
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
                _ => {}
            }
        }
    });
}
