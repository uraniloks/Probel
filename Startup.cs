using System;
using System.IO;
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
    bool Shortcut(bool create){
        dynamic shell=Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell",true));
        try {
            dynamic link=shell.CreateShortcut(Link);
            try {
                if(create){
                    link.TargetPath=exe;
                    link.WorkingDirectory=Path.GetDirectoryName(exe);
                    link.Arguments=Argument;
                    link.Description="Пробел — автозамена RU + EN";
                    link.Save();
                }
                return String.Equals((string)link.TargetPath,exe,StringComparison.OrdinalIgnoreCase)
                    && (string)link.Arguments==Argument;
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
