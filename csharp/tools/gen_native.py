"""Writes csharp/src/Types.cs, Native.Generated.cs and Elliptic.cs from capi/include/ricemath_elliptic.h.

Run from the repository root: python3 -I csharp/tools/gen_native.py
"""

import re

HEADER = open('capi/include/ricemath_elliptic.h', encoding='utf-8').read().split('\n')


def pas(s):
    return ''.join(p[:1].upper() + p[1:] for p in s.split('_'))


PRIM = {'double': 'double', 'float': 'float', 'int32_t': 'int', 'int64_t': 'long', 'uint8_t': 'byte',
        'uint32_t': 'uint', 'uint64_t': 'ulong', 'size_t': 'nuint', 'void': 'void'}


def ty(c):
    c = c.strip()
    if c in PRIM:
        return PRIM[c]
    assert c.startswith('rm_elliptic_'), c
    return pas(c[len('rm_elliptic_'):])


def doc(s):
    s = s.replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')
    return re.sub(r'`([^`]*)`', r'<c>\1</c>', s)


structs = []
funcs = []
pending = None
for ln in HEADER:
    m = re.match(r'typedef struct \{(.*)\} (\w+);', ln)
    if m:
        if m.group(2) != 'rm_elliptic_error_detail':
            fs = [f.strip().rsplit(' ', 1) for f in m.group(1).split(';') if f.strip()]
            structs.append((ty(m.group(2)), [(ty(a), pas(b)) for a, b in fs]))
        continue
    m = re.match(r'/\* (.*) \*/$', ln)
    if m:
        pending = m.group(1)
        continue
    m = re.match(r'^(const char \*|\w+) ?(rm_elliptic_\w+)\((.*)\);$', ln)
    if m:
        ret, name, args = m.groups()
        ps = [] if args == 'void' else [a.strip() for a in args.split(',')]
        funcs.append((ret.strip(), name, ps, pending))

out = ['namespace RiceMath.EllipticModular;', '']
for n, fs in structs:
    out.append('/// <summary>The C struct of the same name.</summary>')
    out.append('public readonly record struct %s(%s);' % (n, ', '.join('%s %s' % (a, b) for a, b in fs)))
    out.append('')
open('csharp/src/Types.cs', 'w', encoding='utf-8').write('\n'.join(out))

nat = ['using System.Runtime.InteropServices;', '', 'namespace RiceMath.EllipticModular;', '',
       'internal static partial class Native', '{',
       '    internal const string Library = "ricemath_elliptic_modular_capi";', '']
pub = ['using System.Runtime.InteropServices;', '', 'namespace RiceMath.EllipticModular;', '',
       '/// <summary>The functions of the library. Each call is thread safe and keeps no state.</summary>',
       'public static class Elliptic', '{']
last_desc = ''
for ret, name, ps, pend in funcs:
    short = name[len('rm_elliptic_'):]
    P = pas(short)
    entry = '    [LibraryImport(Library, EntryPoint = "%s")]' % name
    if ret == 'int32_t' and short != 'error_kind':
        args, pa, ca = [], [], []
        outt = None
        for p in ps:
            if p.endswith('*out'):
                outt = ty(p[:-4])
                args.append('out %s result' % outt)
                ca.append('out %s result' % outt)
            elif p.endswith('*detail'):
                args.append('ref NativeDetail detail')
                ca.append('ref detail')
            elif p.startswith('const'):
                mm = re.match(r'const (\w+) \*(\w+)', p)
                args.append('in %s %s' % (ty(mm.group(1)), mm.group(2)))
                pa.append('%s %s' % (ty(mm.group(1)), mm.group(2)))
                ca.append('in ' + mm.group(2))
            else:
                t, n = p.rsplit(' ', 1)
                args.append('%s %s' % (ty(t), n))
                pa.append('%s %s' % (ty(t), n))
                ca.append(n)
        nat += [entry, '    internal static partial int %s(%s);' % (P, ', '.join(args)), '']
        if pend:
            last_desc = pend
        pub += ['    /// <summary>%s</summary>' % doc(last_desc),
                '    /// <exception cref="EllipticException">The library rejected the input.</exception>',
                '    public static %s %s(%s)' % (outt, pas(short[:-4] if short.endswith('_f32') else short), ', '.join(pa)),
                '    {',
                '        NativeDetail detail = default;',
                '        int code = Native.%s(%s);' % (P, ', '.join(ca)),
                '        if (code != 0)',
                '        {',
                '            throw EllipticException.FromNative(code, in detail);',
                '        }',
                '',
                '        return result;',
                '    }',
                '']
    elif short == 'error_kind':
        nat += [entry, '    internal static partial int ErrorKind(int code);', '']
    elif short == 'error_kind_name':
        nat += [entry, '    internal static partial nint ErrorKindName(int code);', '']
    elif short == 'version':
        nat += [entry, '    internal static partial nint Version();', '']
        pub += ['    /// <summary>The version text of the C library.</summary>',
                '    /// <returns>The version text.</returns>',
                '    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;',
                '']
    else:
        rt = ty(ret)
        nat += [entry, '    internal static partial %s %s();' % (rt, P), '']
        pt = 'ulong' if rt == 'nuint' else rt
        cast = '(ulong)' if rt == 'nuint' else ''
        pub += ['    /// <summary>The constant %s of the C library.</summary>' % short.replace('_', ' '),
                '    /// <returns>The value.</returns>',
                '    public static %s %s() => %sNative.%s();' % (pt, P, cast, P),
                '']
nat.append('}')
pub.append('}')
open('csharp/src/Native.Generated.cs', 'w', encoding='utf-8').write('\n'.join(nat) + '\n')
open('csharp/src/Elliptic.cs', 'w', encoding='utf-8').write('\n'.join(pub) + '\n')
print(len(funcs), 'functions')
