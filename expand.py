"""Merge ranked wordfreq rows and additional spelling variants for the indexer."""
import gzip
import hashlib
from pathlib import Path
import re
from urllib.request import urlopen

import pymorphy3

DATA = Path("dist/data")
ENGLISH = DATA / "english.txt"
URL = ("https://raw.githubusercontent.com/dwyl/english-words/"
       "20f5cc9b3f0ccc8ce45d814c532b7c2031bba31c/words_alpha.txt")
SHA256 = "3ed0c94610d8bcf7c11bbb49c56aa49c7234d32b66824df91f554169e572da48"


def english():
    if ENGLISH.exists():
        raw = ENGLISH.read_bytes()
    else:
        with urlopen(URL, timeout=60) as response:
            raw = response.read()
    if hashlib.sha256(raw).hexdigest() != SHA256:
        raise ValueError(f"Bad English dictionary checksum. Check {ENGLISH}")
    if not ENGLISH.exists():
        ENGLISH.write_bytes(raw)
    return raw.decode("ascii").splitlines()


def add(out, words, pattern, seen):
    """Both source iterators group identical spellings. index.rs checks uniqueness."""
    valid = re.compile(pattern).fullmatch
    last = None
    count = 0
    for word in words:
        if word != last and word not in seen and valid(word):
            # Bucket 82 (ASCII 33 + 82) is reserved for unranked forms.
            out.write("s" + word + "\n")
            count += 1
        last = word
    return count


def main():
    DATA.mkdir(parents=True, exist_ok=True)
    base = gzip.decompress(Path("words.gz").read_bytes()).decode().splitlines()
    seen = {line[1:] for line in base}
    with (DATA / "full.txt").open("w", encoding="utf-8", newline="\n") as out:
        out.write("\n".join(base) + "\n")
        print("base", len(base), flush=True)
        print("english added", add(out, english(), "[a-z]{3,26}", seen), flush=True)
        forms = pymorphy3.MorphAnalyzer().dictionary.words.iteritems()
        ru = (word for word, _ in forms)
        print("russian added", add(out, ru, "[а-яё]{3,26}", seen), flush=True)


if __name__ == "__main__":
    main()
