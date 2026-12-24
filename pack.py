"""Rebuild words.gz with Python 3, msgpack and the unmodified wordfreq wheel."""
import gzip, hashlib, io, re, sys, zipfile
from pathlib import Path
sys.path.insert(0,"builddeps")
import msgpack

wheel=Path(sys.argv[1] if len(sys.argv)>1 else "freq.zip")
if hashlib.sha256(wheel.read_bytes()).hexdigest()!="4b1c6ecffc6198be3396d5cf871c4423ca71c907c231348d352dd54d62b97473":
    raise ValueError("Expected wordfreq-3.1.1-py3-none-any.whl from PyPI")
with zipfile.ZipFile(wheel) as f, gzip.GzipFile("words.gz","wb",compresslevel=7,mtime=0) as out:
    d=f.read('wordfreq-3.1.1.dist-info/METADATA').decode()
    Path('Wordfreq.txt').write_text('Probel uses wordfreq 3.1.1 by Robyn Speer (https://pypi.org/project/wordfreq/3.1.1/).\nDerived frequency data (words.gz): filtered by script and length, recoded and compressed.\nCompact dictionary (words.idx.gz): the same words and frequency buckets stored in a compressed acyclic graph.\nData distributed under CC BY-SA 4.0 https://creativecommons.org/licenses/by-sa/4.0/\nOriginal credits, sources and licenses follow.\n\n'+d.rstrip()+'\n',encoding='utf-8')
    for lang,pat,old in [('ru','[а-яё]{3,26}',754),('en','[a-z]{3,26}',733)]:
        buckets=msgpack.unpackb(gzip.decompress(f.read('wordfreq/data/large_'+lang+'.msgpack.gz')),raw=False)
        valid=re.compile(pat).fullmatch
        total=0
        for i,words in enumerate(buckets[1:],1):
            # Bucket 81 is a low-confidence word: keep known rare terms out of aggressive correction.
            rank=i//10 if i<=old else 81
            for w in words:
                if valid(w):
                    out.write((chr(33+rank)+w+'\n').encode())
                    total+=1
        print(lang,total)
