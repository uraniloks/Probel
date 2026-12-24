using System;
using System.Windows.Automation;
using System.Windows.Automation.Text;
using System.Threading;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text.RegularExpressions;

internal static class Native {
    internal delegate IntPtr Proc(int code, IntPtr msg, IntPtr data);
    [DllImport("user32.dll",SetLastError=true)] internal static extern IntPtr SetWindowsHookEx(int type,Proc cb,IntPtr module,uint id);
    [DllImport("kernel32.dll")] internal static extern IntPtr GetModuleHandle(string name);
    [DllImport("user32.dll")] internal static extern bool UnhookWindowsHookEx(IntPtr h);
    [DllImport("user32.dll")] internal static extern IntPtr CallNextHookEx(IntPtr h,int code, IntPtr msg, IntPtr data);
    [DllImport("user32.dll")] internal static extern short GetAsyncKeyState(int key);
    [DllImport("user32.dll")] internal static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] internal static extern uint GetWindowThreadProcessId(IntPtr h,out int pid);
    [DllImport("user32.dll")] internal static extern bool RegisterHotKey(IntPtr hwnd,int id,uint mods,uint vk);
    [DllImport("user32.dll")] internal static extern bool UnregisterHotKey(IntPtr hwnd,int id);
    [StructLayout(LayoutKind.Explicit,Size=40)]
    internal struct Input {
        [FieldOffset(0)]internal uint type;
        [FieldOffset(8)]internal ushort vk;
        [FieldOffset(10)]internal ushort scan;
        [FieldOffset(12)]internal uint flags;
    }
    [DllImport("user32.dll")] internal static extern uint SendInput(uint count,Input[] inputs,int size);
    internal static bool Down(int key){return GetAsyncKeyState(key)<0;}
    internal static bool Busy(){return Down(0x10)||Down(0x11)||Down(0x12)||Down(0x5B)||Down(0x5C)||Down(1)||Down(2);}
    internal static int Pid(IntPtr window){int pid;GetWindowThreadProcessId(window,out pid);return pid;}
}

internal sealed class MonitorInput : IDisposable {
    readonly Spelling spelling;
    readonly Native.Proc callback;
    readonly IntPtr hook;
    readonly AutoResetEvent ready=new AutoResetEvent(false);
    volatile bool paused,done;
    volatile int serial;
    internal volatile int OnlyPid=0;
    internal volatile int Changes;
    internal volatile string Status="Жду первого пробела";
    class Request {
        internal int Id,Tick;
        internal IntPtr Window;
        internal bool Undo;
    }
    volatile Request pending;
    class Last {
        internal int Tick;
        internal IntPtr Window;
        internal string Before,After;
        internal int[] Id;
    }
    volatile Last last;
    internal bool Paused {
        get{return paused;}
        set{paused=value;serial++;last=null;}
    }
    internal MonitorInput(Spelling spelling) {
        this.spelling=spelling;
        callback=OnKey;
        hook=Native.SetWindowsHookEx(13,callback,Native.GetModuleHandle(null),0);
        if(hook==IntPtr.Zero)throw new System.ComponentModel.Win32Exception();
        var worker=new Thread(Run){IsBackground=true,Name="Probel"};
        worker.SetApartmentState(ApartmentState.MTA);
        worker.Start();
    }
    public void Dispose(){done=true;Native.UnhookWindowsHookEx(hook);ready.Set();}
    IntPtr OnKey(int code, IntPtr msg, IntPtr data) {
        // Only a plain space schedules work. Other keys cancel a pending edit.
        if(code>=0 && !paused && (msg.ToInt32()==256 || msg.ToInt32()==260) && ((Marshal.ReadInt32(data,8)&16)==0
#if TEST
            || (OnlyPid!=0 && Marshal.ReadInt32(data)==32)
#endif
            )) {
            serial++;
            int vk=Marshal.ReadInt32(data);
            if(vk==32 && !Native.Busy())Queue(false);
            if(vk!=0x11 && vk!=0x12 && vk!=0xA2 && vk!=0xA3 && vk!=0xA4 && vk!=0xA5 &&
                !(vk==0x5A && Native.Down(0x11) && Native.Down(0x12)))last=null;
        }
        return Native.CallNextHookEx(hook,code,msg,data);
    }
    internal void Queue(bool undo) {
        if(paused)return;
        var win=Native.GetForegroundWindow();
        if(win==IntPtr.Zero || (OnlyPid!=0 && Native.Pid(win)!=OnlyPid))return;
        Status="Ввод продолжился до проверки";
        pending=new Request{Window=win,Id=++serial,Undo=undo,Tick=Environment.TickCount};
        ready.Set();
    }
    bool Current(Request req) {
        return !done&&!paused&&req.Id==serial&&Native.GetForegroundWindow()==req.Window &&
            unchecked((uint)(Environment.TickCount-req.Tick))<(req.Undo?1600u:300u);
    }
    void Run(){
        // Warm up UI Automation off the hook thread.
        try{var root=AutomationElement.RootElement;}catch{}
        while(!done){
            bool signalled=ready.WaitOne(1200);
            var prev=last;
            if(prev!=null&&unchecked((uint)(Environment.TickCount-prev.Tick))>12000u)last=null;
            if(!signalled)continue;
            var req=pending;
            try{if(req!=null&&Current(req))Handle(req);}
            catch(Exception ex){Status="Поле недоступно";DebugLog(ex.ToString());/* Inaccessible or disappearing controls are skipped. */}
        }
    }
    [Conditional("TEST")] static void DebugLog(string s){Console.WriteLine(s);}
    static readonly Regex Excluded=new Regex(@"^(?:cmd|powershell|pwsh|windowsterminal|conhost|wezterm-gui|mintty|alacritty|putty|code|code - insiders|devenv|idea64|rider64|cursor|keepass.*|bitwarden|1password|credentialuibroker|mstsc|logonui|windowsterminalpreview|wt|passwordsafe|wezterm|vmconnect|rustdesk|anydesk|teamviewer)$",RegexOptions.IgnoreCase|RegexOptions.CultureInvariant);
    static readonly Regex Tail=new Regex(@"(?:^|[\s(«“""])([a-zA-Zа-яА-ЯёЁ]{2,26})([.,!?…:;]?)\z",RegexOptions.CultureInvariant);
    internal static string Word(string text) {
        if(string.IsNullOrEmpty(text)||!Space(text[text.Length-1]))return null;
        var m=Tail.Match(text.Substring(0,text.Length-1));
        return m.Success?m.Groups[1].Value:null;
    }
    static bool Space(char c){return c==' '||c=='\u00a0';}
    static bool Same(int[] a,int[] b){
        if(a==null||b==null||a.Length==0||a.Length!=b.Length)return false;
        for(int i=0;i<a.Length;i++)if(a[i]!=b[i])return false;
        return true;
    }
    static string Read(TextPattern pattern,bool strict) {
        var ranges=pattern.GetSelection();
        if(ranges.Length!=1)return null;
        var r=ranges[0];
        object ro=r.GetAttributeValue(TextPattern.IsReadOnlyAttribute);
        if(ro is bool) {
            if((bool)ro)return null;
        }else if(strict)return null;
        if(r.CompareEndpoints(TextPatternRangeEndpoint.Start,r,TextPatternRangeEndpoint.End)!=0)return null;
        var next=r.Clone();
        next.MoveEndpointByUnit(TextPatternRangeEndpoint.End,TextUnit.Character,1);
        var nextText=next.GetText(2);
        if(!String.IsNullOrEmpty(nextText)&&!char.IsWhiteSpace(nextText[0]))return null;
        r.MoveEndpointByUnit(TextPatternRangeEndpoint.Start,TextUnit.Character,-32);
        var s=r.GetText(65);
        return s!=null&&s.Length<=64?s:null;
    }
    void Handle(Request req) {
        if(req.Undo){
            while(Current(req)&&(Native.Busy()||Native.Down(0x5A)))Thread.Sleep(10);
        }
        if(!Current(req)||Native.Busy())return;
        Status="Поле недоступно";
        int pid=Native.Pid(req.Window);
        if(pid==0||(OnlyPid!=0&&pid!=OnlyPid))return;
        using(var p=Process.GetProcessById(pid))if(Excluded.IsMatch(p.ProcessName))return;
        AutomationElement el;
        var cache=new CacheRequest();
        cache.Add(AutomationElement.ProcessIdProperty);
        cache.Add(AutomationElement.IsPasswordProperty);
        cache.Add(AutomationElement.IsEnabledProperty);
        cache.Add(AutomationElement.HasKeyboardFocusProperty);
        cache.Add(AutomationElement.ControlTypeProperty);
        cache.Add(TextPattern.Pattern);
        cache.Add(ValuePattern.IsReadOnlyProperty);
        TextPattern tp;
        bool strict;
        for(int attempt=0;;attempt++) {
            if(!Current(req))return;
            using(cache.Activate()) el=AutomationElement.FocusedElement;
            if(el==null||el.Cached.ProcessId!=pid||el.Cached.IsPassword||!el.Cached.IsEnabled)return;
            var type=el.Cached.ControlType;
            strict=type==ControlType.Group;
            object pattern;
            if(el.Cached.HasKeyboardFocus&&(type==ControlType.Edit||type==ControlType.Document||strict)&&
                el.TryGetCachedPattern(TextPattern.Pattern,out pattern)&&pattern!=null){
                if(true.Equals(el.GetCachedPropertyValue(ValuePattern.IsReadOnlyProperty,true)))return;
                tp=(TextPattern)pattern;
                break;
            }
            // Chromium can initially return the host window while accessibility starts up.
            if(attempt!=0||req.Undo)return;
            Thread.Sleep(28);
        }
        var id=el.GetRuntimeId();
        if(!Current(req))return;
        Status="Нет доступа к позиции курсора";
        string text=Read(tp,strict);
        // Some providers expose the old caret for a frame after VK_SPACE.
        for(int retry=0;!req.Undo&&retry<2&&(text==null||text.Length==0||!Space(text[text.Length-1]));retry++) {
            if(!Current(req))return;
            Thread.Sleep(retry==0?18:32);
            if(!Current(req))return;
            AutomationElement refreshed;
            using(cache.Activate())refreshed=AutomationElement.FocusedElement;
            object updated;
            if(refreshed==null||!Same(id,refreshed.GetRuntimeId())||refreshed.Cached.IsPassword||
                !refreshed.Cached.HasKeyboardFocus||!refreshed.Cached.IsEnabled||
                true.Equals(refreshed.GetCachedPropertyValue(ValuePattern.IsReadOnlyProperty,true))||
                !refreshed.TryGetCachedPattern(TextPattern.Pattern,out updated)||updated==null)return;
            tp=(TextPattern)updated;
            text=Read(tp,strict);
        }
        if(text==null)return;
        Status="Нет целого слова у курсора";
        string word=Word(text);
        if(word==null&&!req.Undo)return;
        if(text.Length<3)return;
        int n=text.Length-1;
        if(".,!?…:;".IndexOf(text[n-1])>=0)n--;
        string tail=text.Substring(n).Replace('\u00a0',' ');
        string from=word+tail,to;
        if(req.Undo){
            Status="Нет замены для отмены";
            var prev=last;
            if(prev==null||prev.Window!=req.Window||!Same(prev.Id,id)||!text.Replace('\u00a0',' ').EndsWith(prev.After,StringComparison.Ordinal)||
                unchecked((uint)(Environment.TickCount-prev.Tick))>12000u)return;
            from=prev.After;
            to=prev.Before;
        }else{
            string left=text.Substring(0,n-word.Length);
            int prefix;
            string fixedWord=spelling.FixAfter(left,word,out prefix);
            if(prefix>0)from=left.Substring(left.Length-prefix)+from;
            if(fixedWord==word){Status="Слово проверено, без замены";return;}
            to=fixedWord+tail;
        }
        Status="Изменился ввод или фокус";
        var keys=Replace(from,to);
        if(!Current(req)||Read(tp,strict)!=text)return;
        AutomationElement focus;
        using(cache.Activate())focus=AutomationElement.FocusedElement;
        if(focus==null||!Same(id,focus.GetRuntimeId())||focus.Cached.IsPassword||!focus.Cached.HasKeyboardFocus||
            !focus.Cached.IsEnabled||true.Equals(focus.GetCachedPropertyValue(ValuePattern.IsReadOnlyProperty,true)))return;
        if(Native.Busy()||!Current(req))return;
        if(Native.SendInput((uint)keys.Length,keys,40)==keys.Length) {
            last=req.Undo?null:new Last{Window=req.Window,Id=id,Before=from,After=to,Tick=Environment.TickCount};
            Status=req.Undo?"Замена отменена":"Замена выполнена";
            Changes++;DebugLog("Edit in "+unchecked(Environment.TickCount-req.Tick)+" ms");
        }else Status="Windows отклонила замену";
    }
    static Native.Input[] Replace(string from,string to) {
        int start=0;
        while(start<from.Length&&start<to.Length&&from[start]==to[start])start++;
        var events=new Native.Input[(from.Length+to.Length-2*start)*2];
        int i=0;
        for(int j=start;j<from.Length;j++){
            events[i++]=new Native.Input{type=1,vk=8};
            events[i++]=new Native.Input{type=1,vk=8,flags=2};
        }
        for(int j=start;j<to.Length;j++){
            events[i++]=new Native.Input{type=1,scan=to[j],flags=4};
            events[i++]=new Native.Input{type=1,scan=to[j],flags=6};
        }
        return events;
    }
}
