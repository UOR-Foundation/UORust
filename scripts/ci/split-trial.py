"""Diagnostic-only partition of an already scoped trial into complete rooted closures."""
import hashlib
import json
import shutil
import sys
from pathlib import Path


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def parse(text):
    begin = '\\begin{semanticmodule}'
    end = '\\end{semanticmodule}'
    start = text.index(begin) + len(begin)
    i = start
    tokens = []
    while not text.startswith(end, i):
        need(i < len(text), 'missing module end')
        ch = text[i]
        if ch in ' \t\r\n\x0b\x0c':
            i += 1
            continue
        at = i
        if ch == '"':
            i += 1
            while i < len(text) and text[i] != '"':
                i += 2 if text[i] == '\\' else 1
            need(i < len(text), 'unterminated string')
            i += 1
            value = ''
        elif ch.isalnum() or ch == '_':
            while i < len(text) and (text[i].isalnum() or text[i] == '_'):
                i += 1
            value = text[at:i]
        else:
            i += 1
            value = ch
        tokens.append((at, i, value))
    finish = i
    pos = 0
    blocks = {}
    while pos < len(tokens):
        first = pos
        kind = tokens[pos][2]
        need(kind in ('structure', 'inductive', 'definition', 'theorem') and tokens[pos+1][2] == '{', 'bad declaration')
        pos += 1
        stack = []
        fields = {}
        while True:
            need(pos < len(tokens), 'unclosed declaration')
            token = tokens[pos][2]
            if len(stack) == 1 and token in ('name','mutual') and tokens[pos+1][2] == ':':
                value = tokens[pos+2][2]
                need(token not in fields and value and all(c.isalnum() or c=='_' for c in value) and tokens[pos+3][2] in (',','}'), 'invalid declaration identity')
                fields[token] = value
            if token in ('{','[','('):
                stack.append({'{':'}','[':']','(':')'}[token])
            elif token in ('}',']',')'):
                need(stack and stack.pop() == token, 'unbalanced delimiters')
            pos += 1
            if not stack:
                break
        name = fields['name']
        need(name not in blocks, 'duplicate declaration')
        blocks[name] = (kind, fields.get('mutual'), text[tokens[first][0]:tokens[pos-1][1]], {t[2] for t in tokens[first:pos]})
    return text[:start], blocks, text[finish:]


def closure(text, roots):
    head, blocks, tail = parse(text)
    need(roots and set(roots) <= blocks.keys(), 'unknown or empty root set')
    pending = list(roots)
    kept = set()
    while pending:
        name = pending.pop()
        if name in kept:
            continue
        kept.add(name)
        _, group, _, refs = blocks[name]
        pending.extend(refs & blocks.keys())
        if group is not None:
            pending.extend(n for n,b in blocks.items() if b[1]==group)
    result = head + ''.join('\n'+b[2]+'\n' for n,b in blocks.items() if n in kept) + tail
    _, selected, _ = parse(result)
    need(set(selected)==kept and all(selected[n]==blocks[n] for n in kept), 'declaration drift')
    return result, kept


def split(trial, out):
    source = (trial/'src/Behavior.lex.tex').read_text()
    _, blocks, _ = parse(source)
    need(len(blocks)==165, 'unexpected retained declaration count')
    full, _ = closure(source, list(blocks))
    need(full == source, 'full closure does not reproduce original bytes')
    types = [n for n,b in blocks.items() if b[0] in ('structure','inductive')]
    arithmetic = [n for n,b in blocks.items() if b[0] not in ('structure','inductive') and n.startswith(('mirIntegerCarrier','mirSignedSource','holds_testItemStep','testItemStep'))]
    helper = [n for n,b in blocks.items() if b[0] not in ('structure','inductive') and n.startswith(('closureMirIntHelper','stdAtUorustMirIntHelper','stdSliceIterIterFindClosure','decreases_stdSliceIterIterFindClosure','uorustHelper'))]
    rest = [n for n in blocks if n not in set(types+arithmetic+helper)]
    groups = {'types':types,'integer':arithmetic,'helper':helper,'other':rest}
    need(sum(map(len,groups.values()))==len(blocks) and set().union(*map(set,groups.values()))==set(blocks), 'root partition incomplete')
    evidence = []
    original = {p.relative_to(trial).as_posix():sha(p.read_bytes()) for p in trial.rglob('*') if p.is_file()}
    need(len(original)==84, 'input roster mismatch')
    for group, roots in groups.items():
        result, kept = closure(source, roots)
        dest = out/group
        shutil.copytree(trial,dest)
        (dest/'src/Behavior.lex.tex').write_text(result)
        actual = {p.relative_to(dest).as_posix():sha(p.read_bytes()) for p in dest.rglob('*') if p.is_file()}
        need(actual.keys()==original.keys() and {n for n in actual if actual[n]!=original[n]} <= {'src/Behavior.lex.tex'}, 'non-Behavior input drift')
        evidence.append({'group':group,'roots':roots,'retained':sorted(kept),'declarations':len(kept),'theorems':sum(blocks[n][0]=='theorem' for n in kept),'bytes':len(result.encode()),'behavior_sha256':actual['src/Behavior.lex.tex']})
    need(set().union(*(set(e['retained']) for e in evidence))==set(blocks), 'closure coverage incomplete')
    (out/'split.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(json.dumps([{k:v for k,v in e.items() if k not in ('roots','retained')} for e in evidence],indent=2))


if __name__=='__main__':
    need(len(sys.argv)==3,'usage: split-trial.py TRIAL OUTPUT')
    split(*map(Path,sys.argv[1:]))
