import sys
sys.path.insert(0,"tools")
import check_pages as c
for f in ("cobol/README.md","fortran/README.md"):
    L=open(f).read().split("\n"); out=[]
    for l in L:
        if l.startswith("**Languages:**"): l=c.LANGUAGES
        if f.startswith("cobol") and l.startswith(c.LABELS) and out and out[-1].strip():
            out.append("")
        out.append(l)
    open(f,"w").write("\n".join(out))
