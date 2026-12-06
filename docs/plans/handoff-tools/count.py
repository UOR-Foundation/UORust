import re,sys,subprocess
scope=('uorust::mir::','uorust::lift::','uorust::lex::')
def rows(t):
    out={}
    for blk in re.split(r'\n(?=\[\[)', t):
        m=re.match(r'\[\[(\w+)\]\]',blk)
        if not m: continue
        k=re.search(r'^kappa = "([0-9a-f]+)"',blk,re.M); f=re.search(r'^function = "([^"]+)"',blk,re.M)
        d=re.search(r'^detail = "(.*)"$',blk,re.M)
        if k and f and m.group(1) in ('lifted','residue','foreign','effect'): out[f.group(1)]=(k.group(1),m.group(1),d.group(1) if d else '')
    return out
reg=open(sys.argv[1]).read()
man=subprocess.run(['git','show',sys.argv[2]+':crates/certified/manifest.toml'],capture_output=True,text=True).stdout
c=set(re.findall(r'"([0-9a-f]{64})"',man))
r=rows(reg)
from collections import Counter
print('tables', Counter(v[1] for v in r.values()))
ins={f:v for f,v in r.items() if f.startswith(scope)}
unc={f for f,(k,s,d) in ins.items() if not (s=='lifted' and k in c)}
print('in-scope rows',len(ins),'uncertified',len(unc),'non-lifted',sum(1 for v in ins.values() if v[1]!='lifted'))
if len(sys.argv)>3:
    o=rows(open(sys.argv[3]).read())
    for f in sorted(set(r)|set(o)):
        a=o.get(f); b=r.get(f)
        if (a and a[1])!=(b and b[1]) or (a and b and a[0]!=b[0]):
            print('CHANGE',f,(a[1] if a else None),'->',(b[1] if b else None), '' if not b else b[2][:120])
