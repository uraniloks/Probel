using System;
using System.IO;
using System.Reflection;

// Run in an isolated build folder. This test program is its own update target.
[assembly:AssemblyVersion("1.0.0.0")]
class UpdateTest {
    static int Main(string[] args){
        var exe=Assembly.GetExecutingAssembly().Location;
        byte[] sig=File.ReadAllBytes(args[1]);
        byte[] image=File.ReadAllBytes(args[0]);
        var next=AssemblyName.GetAssemblyName(args[0]).Version;
        if(!Updates.Verified(image,sig))return 1;
        try{Updates.Install(image,sig,Updates.Current);return 2;}catch(InvalidDataException){}
        Updates.Install(image,sig,next);
        if(!File.Exists(exe+".previous")||!Updates.Verified(File.ReadAllBytes(exe),sig))return 3;
        Console.WriteLine("Signed replacement, backup and version gate OK");
        return 0;
    }
}
