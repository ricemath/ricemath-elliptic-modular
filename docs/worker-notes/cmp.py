import sys
sys.path.insert(0,"tools")
import check_pages as c
f=c.sections(open("docs/pages/functions.md").read())
m=c.sections(open("cobol/README.md").read())
for k in ("ellipk","theta3"):
    print(repr(f[k][0])); print(repr(m[k][0]))
