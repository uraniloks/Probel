using System;
using System.IO;
using System.Text;
using System.Drawing;
using System.Reflection;
using System.Threading;
using System.Windows.Forms;
using System.Diagnostics;
[assembly:AssemblyTitle("Пробел")]
[assembly:AssemblyDescription("Локальная автозамена RU / EN")]
[assembly:AssemblyVersion("1.3.2.0")]

internal class Tray : NativeWindow,IDisposable {
    readonly MonitorInput input;
    readonly NotifyIcon icon;
    readonly Spelling spelling;
    readonly ToolStripMenuItem pause;
    readonly string folder=Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),"Probel");
    string exceptions {get{return Path.Combine(folder,"ignore.txt");}}
    readonly bool undoKey, pauseKey;
    readonly Icon appIcon;
    DateTime modified;
    readonly System.Windows.Forms.Timer timer=new System.Windows.Forms.Timer{Interval=1500};
    Updates updates=null;
    volatile bool closed;
    static bool restart;
    static string originalPath;
    static bool atLogin;
    static Startup startup;
    bool restartPending;
    void ReportUpdate(string message,bool installed){
        if(closed)return;
        try{
            dispatcher.BeginInvoke((Action)(()=>{
                if(closed)return;
                icon.ShowBalloonTip(4500,"Пробел",message,ToolTipIcon.Info);
                if(installed)restartPending=true;
            }));
        }catch(InvalidOperationException){}
    }
    readonly Control dispatcher=new Control();
    public Tray() {
        spelling=new Spelling();
        Directory.CreateDirectory(folder);
        if(!File.Exists(exceptions))File.WriteAllText(exceptions,"",Encoding.UTF8);
        Reload();
        input=new MonitorInput(spelling);
#if TEST
        input.OnlyPid=Process.GetCurrentProcess().Id;
#endif
        CreateHandle(new CreateParams());
        pauseKey=Native.RegisterHotKey(Handle,1,0x4003,0x77);
        undoKey=Native.RegisterHotKey(Handle,2,0x4003,0x5A);
        appIcon=Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        var menu=new ContextMenuStrip();
        menu.Font=new Font("Segoe UI",10);
        menu.Items.Add(new ToolStripMenuItem("Пробел "+Updates.Current.ToString(3)+"   •   RU + EN"){Enabled=false});
        menu.Items.Add(new ToolStripSeparator());
        var status=new ToolStripMenuItem(){Enabled=false};
        menu.Items.Add(status);
        menu.Opening+=(s,e)=>status.Text=input.Paused?"Автозамена на паузе":input.Status;
        pause=new ToolStripMenuItem("Пауза",null,(s,e)=>Toggle());
        if(pauseKey)pause.ShortcutKeyDisplayString="Ctrl + Alt + F8";
        menu.Items.Add(pause);
        menu.Items.Add("Проверить автозамену",null,(s,e)=>ShowTest());
        menu.Items.Add("Слова-исключения…",null,(s,e)=>Process.Start("notepad.exe","\""+exceptions+"\""));
#if !TEST
        startup.AddTo(menu);
        dispatcher.CreateControl();
        updates=new Updates(folder,ReportUpdate);
        var auto=new ToolStripMenuItem("Автообновление"){Checked=updates.Enabled};
        auto.Click+=(s,e)=>{
            try{updates.SetEnabled(!auto.Checked);auto.Checked=updates.Enabled;}
            catch(Exception){MessageBox.Show("Не удалось сохранить настройку.","Пробел");}
        };
        menu.Items.Add(auto);
        menu.Items.Add("Проверить обновления",null,(s,e)=>updates.Check(true));
#endif
        menu.Items.Add("Как пользоваться",null,(s,e)=>Help());
        menu.Items.Add(new ToolStripSeparator());
        menu.Items.Add("Выход",null,(s,e)=>Application.Exit());
        icon=new NotifyIcon{Icon=appIcon,Text="Пробел • RU + EN",ContextMenuStrip=menu,Visible=true};
        icon.DoubleClick+=(s,e)=>Toggle();
        timer.Tick+=(s,e)=>{
            Reload();
            if(restartPending&&!input.Paused&&Application.OpenForms.Count==0){
                restart=true;
                Application.Exit();
            }
        };
        timer.Start();
#if TEST
        Console.WriteLine("Tray visible: "+icon.Visible+"; pause: "+pauseKey+"; undo: "+undoKey);
#else
        if(!atLogin)icon.ShowBalloonTip(4000,"Пробел работает","Введите првиет или hlelo и пробел. Меню по правой кнопке.",ToolTipIcon.Info);
#endif
    }
    void Reload(){
        try{
            var date=File.GetLastWriteTimeUtc(exceptions);
            if(date==modified)return;
            spelling.SetExceptions(File.ReadAllText(exceptions,Encoding.UTF8));
            modified=date;
        }catch(IOException){}catch(UnauthorizedAccessException){}
    }
    void Toggle(){
        input.Paused=!input.Paused;
        pause.Text=input.Paused?"Продолжить":"Пауза";
        icon.Text=input.Paused?"Пробел • на паузе":"Пробел • RU + EN";
        icon.Icon=input.Paused?SystemIcons.Information:appIcon;
        icon.ShowBalloonTip(1200,"Пробел",input.Paused?"Автозамена на паузе":"Автозамена включена",ToolTipIcon.Info);
    }
    void ShowTest(){
        var f=new Form{Text="Проверка автозамены",Icon=appIcon,StartPosition=FormStartPosition.CenterScreen,ClientSize=new Size(525,215),Font=new Font("Segoe UI",11),Padding=new Padding(16),AutoScaleMode=AutoScaleMode.Dpi};
        var note=new Label{Dock=DockStyle.Top,Height=68,Text=input.Paused?"Программа на паузе. Включите её через меню в трее.":"Напишите првиет или hlelo и нажмите пробел.\r\n"+(undoKey?"Чтобы вернуть исходное слово, нажмите Ctrl + Alt + Z.":"Горячая клавиша отмены занята другой программой.")};
        var t=new TextBox{Multiline=true,Dock=DockStyle.Fill,Font=new Font("Segoe UI",14)};
        f.Controls.Add(t);f.Controls.Add(note);
        f.Shown+=(s,e)=>t.Focus(); f.Show();f.Activate();
    }
    void Help(){
        MessageBox.Show("Автозамена срабатывает после пробела в поддерживаемых текстовых полях. Язык определяется по слову.\n\n"+
            (undoKey?"Ctrl + Alt + Z возвращает последнее слово в течение 12 секунд, пока курсор сразу после него.":"Ctrl + Alt + Z занято другой программой. Отмена недоступна.")+"\n"+
            (pauseKey?"Ctrl + Alt + F8 или двойной щелчок по значку ставит на паузу и возобновляет работу.":"Для паузы дважды щёлкните по значку.")+
            "\n\nСохраните свои исключения по одному слову на строку. Список обновится автоматически.\n\nПроверка обновлений обращается к GitHub при запуске и каждые 6 часов. Её можно отключить в меню. Пробел не ведёт историю ввода. Проверка выполняется на компьютере. Терминалы, некоторые редакторы кода и поля, помеченные как пароль, пропускаются. Для неизвестных полей и конфиденциальных данных пользуйтесь паузой.","Пробел • RU + EN");
    }
    protected override void WndProc(ref Message m) {
        if(m.Msg==0x312){
            if(m.WParam.ToInt32()==1)Toggle();
            else if(m.WParam.ToInt32()==2)input.Queue(true);
        }
        base.WndProc(ref m);
    }
    public void Dispose(){
        closed=true;
        if(updates!=null)updates.Dispose();
        dispatcher.Dispose();
        timer.Dispose();
        input.Dispose();
        if(pauseKey)Native.UnregisterHotKey(Handle,1);
        if(undoKey)Native.UnregisterHotKey(Handle,2);
        DestroyHandle();
        icon.Visible=false;icon.ContextMenuStrip.Dispose();icon.Dispose();appIcon.Dispose();
    }
    [STAThread]static void Main(string[] args){
        Application.EnableVisualStyles();
        originalPath=Application.ExecutablePath;
        atLogin=Array.IndexOf(args,Startup.Argument)>=0;
        startup=new Startup(Environment.GetFolderPath(Environment.SpecialFolder.Startup),originalPath);
        if(Array.IndexOf(args,"--enable-startup")>=0){
            try{startup.SetEnabled(true);}
            catch(Exception e){MessageBox.Show("Не удалось включить автозапуск. "+e.Message,"Пробел");}
        }
        bool first;
        using(var mutex=new Mutex(true,@"Local\Probel.RuEn.1",out first)) {
            if(!first){
                if(!atLogin)MessageBox.Show("Пробел уже запущен. Ищите значок в трее возле часов.","Пробел");
                return;
            }
            try{using(var tray=new Tray())Application.Run();}
            catch(Exception e){MessageBox.Show(e.Message,"Не удалось запустить Пробел");}
            mutex.ReleaseMutex();
        }
        if(restart){
            try{Process.Start(new ProcessStartInfo(originalPath){UseShellExecute=false});}
            catch{MessageBox.Show("Откройте обновлённый Probel.exe вручную.","Пробел");}
        }
    }
}
