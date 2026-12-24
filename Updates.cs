using System;
using System.IO;
using System.Net;
using System.Reflection;
using System.Security.Cryptography;
using System.Text.RegularExpressions;
using System.Threading;
using System.Web.Script.Serialization;
using System.Windows.Forms;

// No access to editor data. Only stable, signed releases of this repository.
internal sealed class Updates : IDisposable {
    internal const string Repo="uraniloks/Probel";
    const string Name="Probel.exe";
    const int Limit=32*1024*1024;
    internal static readonly Version Current=Assembly.GetExecutingAssembly().GetName().Version;
    readonly string disabled;
    readonly Action<string,bool> report;
    readonly System.Threading.Timer timer;
    volatile bool disposed;
    int busy;
    internal bool Enabled {get{return !File.Exists(disabled);}}
    internal Updates(string folder,Action<string,bool> callback){
        disabled=Path.Combine(folder,"no-updates");
        report=callback;
        timer=new System.Threading.Timer(_=>Check(false),null,TimeSpan.FromSeconds(45),TimeSpan.FromHours(6));
    }
    internal void SetEnabled(bool value){
        if(value)File.Delete(disabled);
        else File.WriteAllText(disabled,"");
    }
    public void Dispose(){disposed=true;timer.Dispose();}
    public sealed class Release {
        public string tag_name {get;set;}
        public bool draft {get;set;}
        public bool prerelease {get;set;}
        public Asset[] assets {get;set;}
    }
    public sealed class Asset {
        public string name {get;set;}
        public string state {get;set;}
        public string digest {get;set;}
        public int size {get;set;}
    }
    internal static Version Stable(Release release){
        if(release==null||release.draft||release.prerelease||
           !Regex.IsMatch(release.tag_name??"",@"\Av(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)\z"))return null;
        Version v;
        if(!Version.TryParse(release.tag_name.Substring(1)+".0",out v))return null;
        return v;
    }
    static byte[] Fetch(string endpoint,int limit) {
        for(int hops=0;hops<5;hops++){
            var uri=new Uri(endpoint);
            if(uri.Scheme!="https"||!uri.IsDefaultPort||uri.UserInfo!=""||
               !(uri.Host=="api.github.com"||uri.Host=="github.com"||uri.Host=="release-assets.githubusercontent.com"||
                 uri.Host=="objects.githubusercontent.com"))throw new InvalidDataException();
            var req=(HttpWebRequest)WebRequest.Create(uri);
            req.UserAgent="Probel/"+Current.ToString(3);
            req.Timeout=18000;req.ReadWriteTimeout=20000;req.AllowAutoRedirect=false;
            using(var response=(HttpWebResponse)req.GetResponse()){
                if((int)response.StatusCode>=300&&(int)response.StatusCode<400){
                    endpoint=new Uri(uri,response.Headers["Location"]).AbsoluteUri;
                    continue;
                }
                if(response.StatusCode!=HttpStatusCode.OK||response.ContentLength>limit)throw new InvalidDataException();
                using(var stream=response.GetResponseStream())
                using(var bytes=new MemoryStream()){
                    byte[] buf=new byte[32768];int n;
                    while((n=stream.Read(buf,0,buf.Length))>0){
                        if(bytes.Length+n>limit)throw new InvalidDataException();
                        bytes.Write(buf,0,n);
                    }
                    return bytes.ToArray();
                }
            }
        }
        throw new InvalidDataException();
    }
    internal static Release Latest(){
        ServicePointManager.SecurityProtocol|=SecurityProtocolType.Tls12;
        var json=System.Text.Encoding.UTF8.GetString(Fetch("https://api.github.com/repos/"+Repo+"/releases/latest",1024*1024));
        return new JavaScriptSerializer().Deserialize<Release>(json);
    }
    static byte[] Download(Release r,string name,int limit) {
        var entry=Array.Find(r.assets,a=>a.name==name&&a.state=="uploaded");
        if(entry==null||entry.size<=0||entry.size>limit)throw new InvalidDataException();
        var data=Fetch("https://github.com/"+Repo+"/releases/download/"+r.tag_name+"/"+name,limit);
        if(data.Length!=entry.size)throw new InvalidDataException();
        using(var sha=SHA256.Create()){
            string hash="sha256:"+BitConverter.ToString(sha.ComputeHash(data)).Replace("-","").ToLowerInvariant();
            if(entry.digest!=hash)throw new InvalidDataException("SHA-256");
        }
        return data;
    }
    internal static bool Verified(byte[] bytes,byte[] signature) {
        if(signature.Length!=384||bytes.Length>Limit)return false;
        using(var reader=new StreamReader(Assembly.GetExecutingAssembly().GetManifestResourceStream("release-public.xml")))
        using(var key=new RSACryptoServiceProvider(new CspParameters(24))){
            key.PersistKeyInCsp=false;
            key.FromXmlString(reader.ReadToEnd());
            return key.VerifyData(bytes,"SHA256",signature);
        }
    }
    internal static byte[] GetBuild(Release r,out byte[] sig){
        if(Stable(r)==null)throw new InvalidDataException();
        sig=Download(r,Name+".sig",512);
        byte[] binary=Download(r,Name,Limit);
        if(!Verified(binary,sig))throw new CryptographicException();
        return binary;
    }
    // Move the running image aside only after the new image is ready.
    // The running process continues until the normal exit path is called.
    internal static void Install(byte[] bytes,byte[] sig,Version version) {
        var path=Application.ExecutablePath;
        if(!String.Equals(Path.GetFileName(path),Name,StringComparison.OrdinalIgnoreCase))
            throw new InvalidOperationException("Для обновлений файл должен называться Probel.exe");
        var temp=path+"."+Guid.NewGuid().ToString("N")+".tmp";
        var backup=path+".previous";
        try{
            using(var stream=new FileStream(temp,FileMode.CreateNew,FileAccess.Write,FileShare.None)){
                stream.Write(bytes,0,bytes.Length);
                stream.Flush(true);
            }
            if(!Verified(File.ReadAllBytes(temp),sig)||AssemblyName.GetAssemblyName(temp).Version!=version||version<=Current)
                throw new InvalidDataException();
            if(File.Exists(backup)){
                if(AssemblyName.GetAssemblyName(backup).Name!=Assembly.GetExecutingAssembly().GetName().Name)
                    throw new IOException("Файл резервной копии занят");
                File.Delete(backup);
            }
            File.Move(path,backup);
            try{File.Move(temp,path);}
            catch{File.Move(backup,path);throw;}
        }finally{if(File.Exists(temp))File.Delete(temp);}
    }
    internal void Check(bool manual){
        if(disposed||(!manual&&!Enabled))return;
        if(Interlocked.CompareExchange(ref busy,1,0)!=0){
            if(manual)report("Проверка уже идёт",false);
            return;
        }
        ThreadPool.QueueUserWorkItem(_=>{
            bool installed=false;
            try{
                var release=Latest();
                Version next=Stable(release);
                if(next==null)throw new InvalidDataException();
                if(next<=Current){
                    if(manual)report("Установлена последняя версия "+Current.ToString(3),false);
                    return;
                }
                byte[] sig;
                byte[] data=GetBuild(release,out sig);
                if(disposed||(!manual&&!Enabled))return;
                Install(data,sig,next);
                installed=true;
                report("Обновлено до "+next.ToString(3),true);
            }catch(Exception e){
                if(manual)report("Не удалось обновить. "+e.Message,false);
            }finally{if(!installed)Interlocked.Exchange(ref busy,0);}
        });
    }
}
