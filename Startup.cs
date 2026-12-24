using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows.Forms;

// The shortcut is the preference. Removing it outside the app also turns startup off.
internal sealed class Startup {
    internal const string Argument="--startup";
    readonly string folder, exe;
    internal string Link {get{return Path.Combine(folder,"Probel.lnk");}}
    internal Startup(string folder,string exe) {
        this.folder=folder;
        this.exe=Path.GetFullPath(exe);
    }
    internal bool Enabled {get{return File.Exists(Link)&&Shortcut(false);}}
    // Invoke the few COM members directly without loading the dynamic C# binder.
    static object Invoke(object obj,string member,BindingFlags action,params object[] args){
        return obj.GetType().InvokeMember(member,action,null,obj,args);
    }
    bool Shortcut(bool create){
        object shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        try {
            object link=Invoke(shell,"CreateShortcut",BindingFlags.InvokeMethod,Link);
            try {
                if(create){
                    Invoke(link,"TargetPath",BindingFlags.SetProperty,exe);
                    Invoke(link,"WorkingDirectory",BindingFlags.SetProperty,Path.GetDirectoryName(exe));
                    Invoke(link,"Arguments",BindingFlags.SetProperty,Argument);
                    Invoke(link,"Description",BindingFlags.SetProperty,"Пробел — автозамена RU + EN");
                    Invoke(link,"Save",BindingFlags.InvokeMethod);
                }
                return String.Equals((string)Invoke(link,"TargetPath",BindingFlags.GetProperty),exe,StringComparison.OrdinalIgnoreCase)
                    && (string)Invoke(link,"Arguments",BindingFlags.GetProperty)==Argument;
            }finally{Marshal.FinalReleaseComObject(link);}
        }finally{Marshal.FinalReleaseComObject(shell);}
    }
    internal void SetEnabled(bool enable){
        if(String.IsNullOrEmpty(folder))throw new IOException("Папка автозагрузки Windows недоступна.");
        if(File.Exists(Link)&&!Enabled)
            throw new IOException("В папке автозагрузки уже есть другой ярлык Probel.lnk. Проверьте его через shell:startup.");
        if(enable&&!File.Exists(Link)){
            Directory.CreateDirectory(folder);
            Shortcut(true);
        }else if(!enable&&File.Exists(Link)){
            File.Delete(Link);
        }
        if(Enabled!=enable)throw new IOException("Windows не сохранила изменение.");
    }
    internal ToolStripMenuItem AddTo(ContextMenuStrip menu){
        var item=new ToolStripMenuItem("Автозапуск с Windows");
        Action refresh=()=>{
            try{item.Checked=Enabled;item.Enabled=true;item.ToolTipText="При входе в вашу учётную запись";}
            catch(Exception e){item.Checked=false;item.Enabled=false;item.ToolTipText=e.Message;}
        };
        refresh();
        menu.Opening+=(s,e)=>refresh();
        item.Click+=(s,e)=>{
            try{SetEnabled(!item.Checked);}
            catch(Exception error){MessageBox.Show("Не удалось изменить автозапуск. "+error.Message,"Пробел");}
            refresh();
        };
        menu.Items.Add(item);
        return item;
    }
}
