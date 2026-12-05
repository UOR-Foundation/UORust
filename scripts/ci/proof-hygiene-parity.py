"""Read-only, checksum-bound retained corpus parity gate. Never proof admission."""
import hashlib
import json
import re
import sys
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

OLD = "324aa0b5369bce2edd8fbef9159fa940faaf9b4d92f7ed3cacb394a1b999392b"
GOLD = "82a07c453a9b76b5dc3369c9156069365d44757264009a8033ae1838cb345a42"
ORIGINAL = "dc86280aa028a200558d1c8d537f5dfc7bb3e7842b77ba6ae2207b233568188e"
EXPECTED = "8062e9aeb3ec58f493d8a8a7331bcc782ddfde9db40c2c801723bdde377ba445"
TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|[A-Za-z_][A-Za-z0-9_]*(?:(?:::|\.)[A-Za-z_][A-Za-z0-9_]*)*|\S')
OPEN = {"(":")", "[":"]", "{":"}"}
CLOSE = set(OPEN.values())

def digest(b):
    return hashlib.sha256(b).hexdigest()

def file_digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f,"sha256").hexdigest()

def scan(s):
    ts = list(TOKEN.finditer(s))
    stack, end = [], {}
    for i,t in enumerate(ts):
        w=t.group()
        if w in OPEN:
            stack.append((i,OPEN[w]))
        elif w in CLOSE:
            assert stack and stack[-1][1]==w, ("unbalanced",t.start())
            a,_=stack.pop()
            end[a]=i
    assert not stack
    return ts,end

def top(ts,end,a,b):
    while a<b:
        yield a
        a=end.get(a,a)+1

def split(s):
    ts,end=scan(s)
    if not ts:
        return []
    start=0
    result=[]
    for i in top(ts,end,0,len(ts)):
        if ts[i].group()==",":
            result.append(s[start:ts[i].start()].strip())
            start=ts[i].end()
    if s[start:].strip():
        result.append(s[start:].strip())
    return result

def fields(s):
    result={}
    assert s.startswith("{") and s.endswith("}")
    for item in split(s[1:-1]):
        key,sep,value=item.partition(":")
        assert sep and key.strip() not in result
        result[key.strip()]=value.strip()
    return result

def array(s):
    assert s.startswith("[") and s.endswith("]")
    return split(s[1:-1])

def module(s):
    begin=s.index(r"\begin{semanticmodule}")+len(r"\begin{semanticmodule}")
    finish=s.index(r"\end{semanticmodule}",begin)
    inner=s[begin:finish]
    ts,end=scan(inner)
    result={}
    i=0
    while i<len(ts):
        kind=ts[i].group()
        assert kind in {"definition","theorem","structure","inductive"} and ts[i+1].group()=="{"
        j=end[i+1]
        block=inner[ts[i].start():ts[j].end()]
        fs=fields(inner[ts[i+1].start():ts[j].end()])
        name=fs["name"]
        assert name not in result
        result[name]=(kind,fs,block)
        i=j+1
    assert len(result)==2634
    return s[:begin],s[finish:],result

def row(kind,f):
    d={"kind":kind,"name":f["name"]}
    if kind not in {"definition","theorem"}:
        return d
    allowed={"name","type_parameters","parameters","axioms","result","body","statement","proof","recursive_argument","termination","mutual"}
    assert set(f)<=allowed
    for key in ("type_parameters","axioms"):
        d[key]=array(f.get(key,"[]"))
    d["parameters"]=[]
    for p in array(f["parameters"]):
        name,sep,ty=p.partition(":")
        assert sep and re.fullmatch(r"[A-Za-z_][A-Za-z0-9_]*",name.strip())
        d["parameters"].append([name.strip(),ty.strip()])
    for key in ("result","body","statement","proof","mutual"):
        if key in f:d[key]=f[key]
    if "recursive_argument" in f:d["recursive"]=f["recursive_argument"]
    if "termination" in f:
        t=fields(f["termination"])
        assert set(t)=={"evidence","measure"}
        d["termination"]=[t["measure"],array(t["evidence"])]
    return d

def normalize(block):
    # Exact token equality except fresh-name spelling and whitespace outside
    # quoted literals. Fresh names were absent from the original corpus.
    aliases={}
    out=[]
    for t in TOKEN.finditer(block):
        w=t.group()
        if re.fullmatch(r"uorustBound[0-9]+",w):
            w=aliases.setdefault(w,"@fresh"+str(len(aliases)))
        out.append(w)
    return out

def prepare(old,gold,root,evidence):
    assert file_digest(old)==OLD and file_digest(gold)==GOLD
    root.mkdir(parents=True,exist_ok=False)
    with zipfile.ZipFile(old) as z:
        manifest={name.removeprefix("./"):sha for sha,name in (l.split("  ",1) for l in z.read("catalogue-inputs.sha256").decode().splitlines())}
        assert len(manifest)==85
        actual={}
        with tarfile.open(fileobj=z.open("diagnostic-inputs.tar.gz"),mode="r|gz") as t:
            for m in t:
                if not m.name.startswith("order-catalogue/") or m.isdir():continue
                name=m.name.removeprefix("order-catalogue/")
                p=PurePosixPath(name)
                assert not p.is_absolute() and ".." not in p.parts and m.isfile()
                assert name in manifest and name not in actual
                b=t.extractfile(m).read()
                actual[name]=digest(b)
                assert actual[name]==manifest[name],name
                p=root.joinpath(*p.parts)
                p.parent.mkdir(parents=True,exist_ok=True)
                p.write_bytes(b)
        assert actual==manifest
    b=(root/"src/Behavior.lex.tex").read_bytes()
    assert digest(b)==ORIGINAL
    with zipfile.ZipFile(gold) as z:
        g=z.read("Behavior.diagnostic-combined.lex.tex")
    assert digest(g)==EXPECTED
    (evidence/"original.lex.tex").write_bytes(b)
    (evidence/"expected.lex.tex").write_bytes(g)
    _,_,source=module(b.decode())
    _,_,expected=module(g.decode())
    assert source.keys()==expected.keys()
    assert not re.search(r"\buorustBound[0-9]+\b",b.decode())
    rows=[row(kind,f) for kind,f,_ in source.values()]
    (evidence/"corpus.json").write_text(json.dumps(rows))
    print("verified 85 archived inputs; 2634 declaration rows")

def compare(root,evidence):
    before=(evidence/"original.lex.tex").read_text()
    golden=(evidence/"expected.lex.tex").read_text()
    prefix,suffix,src=module(before)
    _,_,expected=module(golden)
    actual=json.loads((evidence/"actual.json").read_text())
    assert set(actual)=={n for n,(k,_,_) in src.items() if k in {"definition","theorem"}}
    problems=[]
    blocks=[]
    for n,(kind,_,gold) in expected.items():
        block=actual.get(n,src[n][2])
        if normalize(block)!=normalize(gold):
            problems.append(n)
        blocks.append(block)
    (evidence/"parity.json").write_text(json.dumps({"declarations":len(expected),"production_terms":len(actual),"mismatches":problems,"acceptance":False},indent=2))
    print("retained-corpus parity mismatches:",len(problems),problems[:30])
    assert not problems, "production vs validated diagnostic differs"
    out=prefix+"\n"+"\n\n".join(blocks)+"\n"+suffix
    (root/"src/Behavior.lex.tex").write_text(out)
    (evidence/"Behavior.production-replay.lex.tex").write_text(out)

if __name__=="__main__":
    mode=sys.argv[1]
    if mode=="prepare":prepare(*map(Path,sys.argv[2:]))
    elif mode=="compare":compare(*map(Path,sys.argv[2:]))
    else:raise ValueError(mode)
