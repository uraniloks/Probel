using System;
using System.IO;
using System.Collections.Generic;
using System.Diagnostics;
using System.Text;
class Bench {
 static void Report(Spelling s,string label,IEnumerable<string> pairs) {
    int total=0,ok=0,wrong=0;
    var missed=new List<string>();var bad=new List<string>();
    var sw=Stopwatch.StartNew();
    foreach(string pair in pairs) {
       var x=pair.Split(':');string w=x[0],expected=x.Length==2?x[1]:w;
       string output=s.Fix(w);
       total++;
       if(output==expected)ok++;
       else if(w!=output){wrong++;if(bad.Count<14)bad.Add(w+">"+output);}
       else if(missed.Count<15)missed.Add(w);
    }
    Console.WriteLine(label+" "+ok+"/"+total+" wrong "+wrong+" "+sw.ElapsedMilliseconds+"ms; missed "+string.Join(" ",missed)+"; "+string.Join(" ",bad));
 }
 static void Main(){
   Console.OutputEncoding=Encoding.UTF8;
   var s=new Spelling();
   foreach(string line in File.ReadAllLines("bench.txt")){
      string[] split=line.Split('|');Report(s,split[0],split[1].Split(' '));
   }
   foreach(string file in new[]{"swap","omit","near","twice","valid","repeat","moved"})Report(s,file,File.ReadAllLines(file+".dat"));
 }
}
