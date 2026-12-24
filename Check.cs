using System;
using System.Windows.Forms;
using System.Diagnostics;
using System.Threading;
using System.Text;
using System.Windows.Automation;
class Check {
    [System.Runtime.InteropServices.DllImport("user32.dll")]static extern bool SetForegroundWindow(IntPtr w);

    [System.Runtime.InteropServices.DllImport("user32.dll")]static extern bool AttachThreadInput(uint a,uint b,bool enable);
    [System.Runtime.InteropServices.DllImport("kernel32.dll")]static extern uint GetCurrentThreadId();
    static int fails,total;
    static void Eq(string tag,string got,string want) {
        total++;
        if(got!=want){fails++;Console.WriteLine("FAIL "+tag+" got ["+got+"] expected ["+want+"]");}
    }
    static void Wait(int ms) {
        var t=Stopwatch.StartNew();
        while(t.ElapsedMilliseconds<ms){Application.DoEvents();Thread.Yield();}
    }
    static void Ui(Spelling s){
        using(var f=new Form{Text="Probel — проверка",Width=470,Height=130,StartPosition=FormStartPosition.CenterScreen})
        using(var input=new MonitorInput(s){OnlyPid=Process.GetCurrentProcess().Id}){
            var box=new TextBox{Multiline=true,Dock=DockStyle.Fill};
            f.Controls.Add(box);int tmp; uint fg=Native.GetWindowThreadProcessId(Native.GetForegroundWindow(),out tmp), me=Native.GetWindowThreadProcessId(f.Handle,out tmp);
            AttachThreadInput(me,fg,true);f.Show();f.Activate();SetForegroundWindow(f.Handle);box.Focus();AttachThreadInput(me,fg,false);Wait(450);Console.WriteLine("win "+f.Handle+" foreground "+Native.GetForegroundWindow()+" focus "+box.Focused);
            if(Native.GetForegroundWindow()!=f.Handle||!box.Focused){Console.WriteLine("Test window not focused");fails++;return;}
            Action<string,string> test=(a,b)=>{
                if(Native.GetForegroundWindow()!=f.Handle||!box.Focused)throw new Exception("Test window lost focus");
                box.Text=a;box.SelectionStart=a.Length;
                input.Queue(false);Wait(350);
                Eq("UI "+a,box.Text,b);
            };
            box.Text="првиет";box.SelectionStart=box.Text.Length;
            var space=new Native.Input[]{new Native.Input{type=1,vk=32},new Native.Input{type=1,vk=32,flags=2}};
            Native.SendInput(2,space,40);Wait(350);
            Eq("hook",box.Text,"привет ");
            input.Queue(true);Wait(400);Eq("undo",box.Text,"првиет ");
            test("да яне ","да я не ");
            input.Queue(true);Wait(350);Eq("undo split",box.Text,"да яне ");
            test("мы говорим мвродве ","мы говорим мы вроде ");
            input.Queue(true);Wait(350);Eq("undo split 2",box.Text,"мы говорим мвродве ");
            test("получиил ","получил ");
            test("вы получиил ","вы получили ");
            test("ты получиил ","ты получил ");
            test("перейди вк сообщени ","перейди в сообщения ");
            input.Queue(true);Wait(350);Eq("undo phrase",box.Text,"перейди вк сообщени ");
            test("новые сообщения бюсервера ","новые сообщения сервера ");
            test("приложение ВК ","приложение ВК ");
            test("перейди вк ","перейди вк ");
            s.SetExceptions("вк");
            test("перейди вк сообщени ","перейди вк сообщения ");
            s.SetExceptions("");
            test("Hi hlelo! ","Hi hello! ");
            test("пиздец ","пиздец ");
            test("friend ","friend ");
            test("hello\r\nПрвиет ","hello\r\nПривет ");
            input.Paused=true;test("teh ","teh ");input.Paused=false;
            box.Text="teh ";box.SelectAll();input.Queue(false);Wait(330);Eq("selection",box.Text,"teh ");
            box.SelectionStart=4;box.ReadOnly=true;test("teh ","teh ");box.ReadOnly=false;
            box.Multiline=false;box.UseSystemPasswordChar=true;box.Focus();test("teh ","teh ");
            box.UseSystemPasswordChar=false;box.Focus();test("teh ","the ");
            box.Text="првиет ";box.SelectionStart=7;input.Queue(false);box.AppendText("д");Wait(350);Eq("fast",box.Text,"првиет д");
            Console.WriteLine("UI changes "+input.Changes);
        }
    }
    static int Electron(Spelling s){
        string log=System.IO.Path.GetFullPath("electron-test/test.log");
        System.IO.File.WriteAllText(log,"");
        System.IO.File.Delete(log+".ready");
        var info=new ProcessStartInfo(@"electron-test\dist\electron.exe","electron-test/main.js"){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true,StandardOutputEncoding=Encoding.UTF8
        };
        using(var host=new Form{Text="Пробел — запуск проверки",Width=330,Height=84,StartPosition=FormStartPosition.CenterScreen}){
            int dummy;uint old=Native.GetWindowThreadProcessId(Native.GetForegroundWindow(),out dummy),thread=GetCurrentThreadId();
            AttachThreadInput(thread,old,true);host.Show();host.Activate();SetForegroundWindow(host.Handle);AttachThreadInput(thread,old,false);
            Wait(100);
        using(var p=Process.Start(info))
        using(var input=new MonitorInput(s){OnlyPid=p.Id}){
            var limit=Stopwatch.StartNew();
            int index=0,steps=0;
            while(limit.ElapsedMilliseconds<25000){
                Wait(4);
                string[] lines;
                try{using(var f=new System.IO.FileStream(log,System.IO.FileMode.Open,System.IO.FileAccess.Read,System.IO.FileShare.ReadWrite))
                using(var reader=new System.IO.StreamReader(f))lines=reader.ReadToEnd().Split(new[]{'\n'},StringSplitOptions.RemoveEmptyEntries);}catch(System.IO.IOException){continue;}
                if(index>=lines.Length){if(p.HasExited)break;continue;}
                string msg=lines[index++];
                if(msg=="SPACE"||msg=="UNDO"){
                    if(Native.Pid(Native.GetForegroundWindow())!=p.Id){Console.WriteLine("active handle="+Native.GetForegroundWindow()+" test="+p.MainWindowHandle+"; not focused at "+limit.ElapsedMilliseconds+" alive "+!p.HasExited+" step "+steps);return 9;}
                    if(msg=="SPACE"){Console.WriteLine("before "+steps+" "+input.Status);
                        var space=new Native.Input[]{new Native.Input{type=1,vk=32},new Native.Input{type=1,vk=32,flags=2}};
                        Native.SendInput(2,space,40);
                    }else input.Queue(true);
                    System.IO.File.WriteAllText(log+".ready",(++steps).ToString());
                }else if(msg.StartsWith("WINDOW ")){
                    var win=new IntPtr(long.Parse(msg.Substring(7)));
                    if(Native.Pid(win)!=p.Id)return 10;
                    int tmp;
                    uint fg=Native.GetWindowThreadProcessId(Native.GetForegroundWindow(),out tmp),me=GetCurrentThreadId();
                    if(Native.Pid(Native.GetForegroundWindow())!=p.Id){
                        AttachThreadInput(me,fg,true);SetForegroundWindow(win);AttachThreadInput(me,fg,false);
                    }
                    Console.WriteLine("first="+Native.GetForegroundWindow()+" expected "+win);host.Hide();
                    System.IO.File.WriteAllText(log+".ready","ready");
                }else Console.WriteLine(msg);

            }
            Console.WriteLine("Changes: "+input.Changes+" Last status: "+input.Status);
            return p.WaitForExit(1500)?p.ExitCode:7;
        }
        }
    }
    static void Cross(Spelling s){
        var info=new ProcessStartInfo(Application.ExecutablePath,"--field"){
            UseShellExecute=false,CreateNoWindow=true,RedirectStandardInput=true,RedirectStandardOutput=true
        };
        using(var p=Process.Start(info))
        using(var input=new MonitorInput(s){OnlyPid=p.Id}){
            p.StandardInput.WriteLine("start");
            var limit=Stopwatch.StartNew();
            while(!p.HasExited&&limit.ElapsedMilliseconds<15000)Wait(10);
            if(!p.HasExited)throw new Exception("Test timed out");
            Console.Write(p.StandardOutput.ReadToEnd());
            Eq("cross-process",p.ExitCode.ToString(),"0");
            Eq("cross-process edit count",input.Changes.ToString(),"9");
        }
    }
    static int Field(){
        Console.ReadLine();
        using(var f=new Form{Text="Пробел — тест в отдельной программе",Width=470,Height=130,StartPosition=FormStartPosition.CenterScreen}){
            var box=new TextBox{Multiline=true,Dock=DockStyle.Fill};
            f.Controls.Add(box);
            int tmp;
            uint fg=Native.GetWindowThreadProcessId(Native.GetForegroundWindow(),out tmp), me=Native.GetWindowThreadProcessId(f.Handle,out tmp);
            AttachThreadInput(me,fg,true);f.Show();f.Activate();SetForegroundWindow(f.Handle);box.Focus();AttachThreadInput(me,fg,false);Wait(350);
            foreach(string item in new[]{"Првиет:Привет","I say hlelo:I say hello","бля:бля","fucking:fucking","это опечтака:это опечатка"}){
                string[] words=item.Split(':');
                box.Text=words[0];box.SelectionStart=box.Text.Length;
                if(Native.GetForegroundWindow()!=f.Handle||!box.Focused)return 12;
                var space=new Native.Input[]{new Native.Input{type=1,vk=32},new Native.Input{type=1,vk=32,flags=2}};
                Native.SendInput(2,space,40);Wait(400);
                Eq("external "+words[0],box.Text,words[1]+" ");
            }
            box.Clear();
            foreach(string w in InputPhrase.Split(' ')) {
                if(Native.GetForegroundWindow()!=f.Handle||!box.Focused)return 12;
                box.AppendText(w);
                var space=new Native.Input[]{new Native.Input{type=1,vk=32},new Native.Input{type=1,vk=32,flags=2}};
                Native.SendInput(2,space,40);Wait(105);
            }
            Eq("full sentence",box.Text,CorrectPhrase+" ");
        }
        return fails;
    }
    const string InputPhrase="яне успел провреить serach и упаковать пордаок но првиет уже набрал сейчас дотуспно";
    const string CorrectPhrase="я не успел проверить search и упаковать подарок но привет уже набрал сейчас доступно";
    static void CheckStartup(){
        var folder=System.IO.Path.Combine(System.IO.Path.GetTempPath(),"Probel "+Guid.NewGuid().ToString("N"));
        System.IO.Directory.CreateDirectory(folder);
        var app=new Startup(folder,Application.ExecutablePath);
        try{
            using(var menu=new ContextMenuStrip()){
                var toggle=app.AddTo(menu);
                Eq("off by default",toggle.Checked.ToString(),"False");
                toggle.PerformClick();
                Eq("on after click",(toggle.Checked&&app.Enabled).ToString(),"True");
                app.SetEnabled(true);
                Eq("single shortcut",System.IO.Directory.GetFiles(folder).Length.ToString(),"1");
                var second=new Startup(folder,Application.ExecutablePath);
                var item=second.AddTo(menu);
                Eq("remember enabled",item.Checked.ToString(),"True");
                item.PerformClick();
                Eq("remove shortcut",System.IO.File.Exists(app.Link).ToString(),"False");
                Eq("remember disabled",new Startup(folder,Application.ExecutablePath).AddTo(menu).Checked.ToString(),"False");
                app.SetEnabled(true);
                System.IO.File.Delete(app.Link);
                Eq("external removal",app.Enabled.ToString(),"False");
                System.IO.File.WriteAllText(app.Link,"another file");
                try{app.SetEnabled(false);}catch(Exception){}
                Eq("foreign file",System.IO.File.ReadAllText(app.Link),"another file");
            }
        }finally{
            System.IO.File.Delete(app.Link);
            System.IO.Directory.Delete(folder);
        }
    }
    static int ValidateIndex(){
        var index=new WordIndex();
        int count=0;
        using(var input=System.IO.File.OpenRead("words.gz"))
        using(var gzip=new System.IO.Compression.GZipStream(input,System.IO.Compression.CompressionMode.Decompress))
        using(var rows=new System.IO.StreamReader(gzip,Encoding.UTF8)){
            string line;
            while((line=rows.ReadLine())!=null){
                byte rank;
                if(!index.TryGetValue(line.Substring(1),out rank)||rank!=line[0]-33){
                    Console.WriteLine("Index mismatch at row "+(count+1));return 1;
                }
                count++;
            }
        }
        Console.WriteLine(count+" word frequencies verified");
        return count==955687?0:1;
    }
    [STAThread]static int Main(string[] args){
        Console.OutputEncoding=Encoding.UTF8;
        if(args.Length>0 && args[0]=="index")return ValidateIndex();
        if(args.Length>0 && args[0]=="--field")return Field();
        if(args.Length>0 && args[0]=="tray"){Application.EnableVisualStyles();using(var tray=new Tray()){Wait(400);}return 0;}
        if(args.Length>0 && args[0]=="release"){
            var release=Updates.Latest();
            byte[] signature;
            var bytes=Updates.GetBuild(release,out signature);
            Console.WriteLine("Signed GitHub release "+release.tag_name+", "+bytes.Length+" bytes");
            return Updates.Stable(release)==Updates.Current?0:1;
        }
        if(args.Length>2&&args[0]=="verify"){
            var bytes=System.IO.File.ReadAllBytes(args[1]);
            var sig=System.IO.File.ReadAllBytes(args[2]);
            Eq("valid signature",Updates.Verified(bytes,sig).ToString(),"True");
            bytes[100]^=1;
            Eq("tamper",Updates.Verified(bytes,sig).ToString(),"False");
            Console.WriteLine("Signature tests: "+fails+" failures");return fails;
        }
        CheckStartup();
        Eq("stable",Updates.Stable(new Updates.Release{tag_name="v2.10.0"}).ToString(),"2.10.0.0");
        Eq("draft",Updates.Stable(new Updates.Release{tag_name="v3.0.0",draft=true})==null?"ok":"bad","ok");
        Eq("prerelease",Updates.Stable(new Updates.Release{tag_name="v4.0.0",prerelease=true})==null?"ok":"bad","ok");
        Eq("invalid",Updates.Stable(new Updates.Release{tag_name="v4.0.0-beta"})==null?"ok":"bad","ok");
        var s=new Spelling();
        if(args.Length>0 && args[0]=="electron")return Electron(s);
        foreach(string pair in new[]{"ен:не","Ен:Не","ЕН:ЕН","он:он","en:en","испрвляется:исправляется","исрпавляешь:исправляешь","фиксишьи:фиксишь","фиксит:фиксит","пзидец:пзидец","хукеов:хукеов","ебанный:ебанный","бляя:бляя","братан:братан","фиксишь:фиксишь","дедом:дедом","хуево:хуево","играешь:играешь","тестируешь:тестируешь"}){
            var parts=pair.Split(':');Eq(parts[0],s.Fix(parts[0]),parts[1]);
        }
        foreach(string pair in "получиил:получил дотуспно:доступно пордаок:подарок сообшение:сообщение сревер:сервер устновить:установить интрнет:интернет магазн:магазин даставка:доставка распсиание:расписание серевр:сервер avaiable:available serach:search upadte:update enviroment:environment аккаунт:аккаунт фризы:фризы".Split(' ')){
            string[] a=pair.Split(':');Eq(a[0],s.Fix(a[0]),a[1]);
        }
        int prefix;
        Eq("prev",s.FixAfter("ты ","получиил",out prefix),"получил");
        Eq("plural",s.FixAfter("вы ","получиил",out prefix),"получили");
        Eq("upper VK",s.FixAfter("перейди ВК ","сообщени",out prefix),"сообщения");
        Eq("prefix",prefix.ToString(),"0");
        Eq("phrase",string.Join(" ",Array.ConvertAll(InputPhrase.Split(' '),s.Fix)),CorrectPhrase);
        foreach(string pair in new[]{"даты:даты","кенты:кенты","типо:типа","прога:прога","ткаок:такое","мвродве:мы вроде","Яне:Я не","незнаю:не знаю","потомучто:потому что","alot:a lot","гед:где","diffrnt:different","првеит:привет","привет:привет","воркает:воркает","блять:блять","приложнеие:приложение","чтл:что","слуичлось:случилось"}) {
            string[] a=pair.Split(':');Eq(a[0],s.Fix(a[0]),a[1]);
        }
        foreach(string pair in "првиет:привет програму:программу компютер:компьютер клавитура:клавиатура сдлеай:сделай Првиет:Привет спасбо:спасибо Превет:Привет спсаибо:спасибо праивет:привет тестирвоание:тестирование сегодян:сегодня hlelo:hello Hlelo:Hello helo:hello teh:the recieve:receive wrold:world becuase:because freind:friend diffrent:different mesage:message tommorow:tomorrow headphoens:headphones клавиатуар:клавиатура".Split(' ')){
            var x=pair.Split(':');Eq(x[0],s.Fix(x[0]),x[1]);
        }
        foreach(string w in "хуй хуя хули хуйня хуйню хуйло хуйням хуево охуеть охуел ахуеть хуёво пиздец пизда пиздёж пиздатый ебать еблан ёбаный ебаный ебейший заебись заебал ебашить поебать отъебись ёпта епт бля блядь блять бляяять блятб нахуй похуй сука суки сукка сучка говно пидор пиздц мразь хер мудак долбаеб долбоёб жопа залупа блин пиздецц ахуенно хз щас спс чё епт лол крч ща спасиб норм харош ахахах Fuck fuck fuckin fucking fucker fucked fuckkk bullshit shit shittt shitty shite bitch bitchh cunt motherfucker dickhead asshole wtf lmao damn fck idiot shithead piss crap ass shitstorm прив привет приветик народ давай слово комп котик клава чел тебя уже что как нет будет мир Hello hello wOrld TeH TEH test TEST тЕСт абв123 привет! WiFi дoм hello_world foo@bar".Split(' '))Eq(w,s.Fix(w),w);
        s.SetExceptions("пРвИет\nhelo");Eq("exception",s.Fix("Првиет"),"Првиет");Eq("exception",s.Fix("helo"),"helo");s.SetExceptions("");
        foreach(string a in new[]{"@првиет ","https://wrold ","1teh ","x_helo ","abc@teh ","#првиет ","abc-teh ","foo.bar ","teh  ","teh","teh\n","💡teh "})Eq("ignore "+a,MonitorInput.Word(a),null);
        Eq("word",MonitorInput.Word("ну првиет! "),"првиет");
        if(args.Length>0){if(args[0]=="cross")Cross(s);else Ui(s);}
        Console.WriteLine(total+" tests, "+fails+" failures");return fails;
    }
}
