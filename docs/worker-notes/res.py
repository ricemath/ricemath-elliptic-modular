import re
files="README.md docs/ada.md docs/c-api.md docs/excel.md docs/matlab.md docs/pages/functions.md docs/perl.md go/README.md python/README.md r/README.md wasm/js/README.md".split()
cob="[COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md)"
for f in files:
    L=open(f).read().split("\n")
    assert L[2].startswith("<<<<<<<") and L[4]=="=======" and L[6].startswith(">>>>>>>"),f
    theirs=L[5]
    if "cobol/README.md" not in theirs:
        m=re.search(r"\[Perl\]\([^)]*\)",theirs); assert m,f
        theirs=theirs[:m.end()]+" | "+cob+theirs[m.end():]
    open(f,"w").write("\n".join(L[:2]+[theirs]+L[7:]))
