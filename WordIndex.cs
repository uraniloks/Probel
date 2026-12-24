using System;
using System.IO;
using System.IO.Compression;
using System.Reflection;

// Immutable flat dictionary produced by index.rs. Word offsets are 24 bits.
internal sealed class WordIndex {
    readonly uint[] data;
    internal WordIndex() {
        using(var file=Assembly.GetExecutingAssembly().GetManifestResourceStream("words.idx.gz"))
        using(var gzip=new GZipStream(file,CompressionMode.Decompress))
        using(var reader=new BinaryReader(gzip)) {
            int length=reader.ReadInt32();
            if(!BitConverter.IsLittleEndian||length<12||length>0x4000000||length%4!=0)
                throw new InvalidDataException("Invalid word index");
            data=new uint[length/4];
            // Avoid holding a second full-size copy while decompressing.
            byte[] buffer=new byte[32768];
            for(int offset=0;offset<length;){
                int n=gzip.Read(buffer,0,Math.Min(length-offset,buffer.Length));
                if(n==0)throw new EndOfStreamException();
                Buffer.BlockCopy(buffer,0,data,offset,n);
                offset+=n;
            }
            if(gzip.ReadByte()!=-1)throw new InvalidDataException();
        }
    }

    internal int Root(string word){return (int)data[word[0]<128?1:2];}
    internal int FrequentEnd(int node){return node+1+(int)(data[node]>>16);}
    internal int Target(int arc){return (int)(data[arc]&0xffffff);}
    internal char Letter(int arc){
        int c=(int)(data[arc]>>24);
        return (char)(c<97?c+0x400:c);
    }
    internal int Child(int node,char letter,bool frequentOnly){
        uint code=(uint)(letter<128?letter:letter-0x400);
        int end=frequentOnly?FrequentEnd(node):node+1+(byte)(data[node]>>8);
        for(int p=node+1;p<end;p++){
            if(data[p]>>24==code)return Target(p);
        }
        return 0;
    }
    internal byte Rank(int node){return (byte)data[node];}
    internal bool TryGetValue(string word,out byte rank){
        rank=0;
        if(word.Length==0)return false;
        int node=Root(word);
        foreach(char c in word){
            node=Child(node,c,false);
            if(node==0)return false;
        }
        rank=Rank(node);
        return rank!=0;
    }
    internal bool ContainsKey(string word){byte rank;return TryGetValue(word,out rank);}
    internal byte this[string word]{
        get {byte rank;if(!TryGetValue(word,out rank))throw new InvalidDataException();return rank;}
    }
}
