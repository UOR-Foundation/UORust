"""Reconstruct a diagnostic SDK replay using production token spelling and verified layout."""
import hashlib
import importlib.util
import json
import sys
import zipfile
from pathlib import Path

ARCHIVE = 'dd5c4a19eca3545fa420eb1f6fda8ba61fbdd1ad7e76050c60297543afccd04b'

def rebuild(parser, archive, output):
    with archive.open('rb') as f:
        if hashlib.file_digest(f, 'sha256').hexdigest() != ARCHIVE:
            raise ValueError('wrong production parity archive')
    spec = importlib.util.spec_from_file_location('retained_parity', parser)
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    with zipfile.ZipFile(archive) as z:
        actual = json.loads(z.read('actual.json'))
        golden = z.read('expected.lex.tex').decode()
        original = z.read('original.lex.tex')
        parity = json.loads(z.read('parity.json'))
    if m.digest(golden.encode()) != m.EXPECTED or m.digest(original) != m.ORIGINAL:
        raise ValueError('reference corpus identity mismatch')
    if parity != {'declarations':2634,'production_terms':2177,'mismatches':[],'acceptance':False}:
        raise ValueError('unexpected retained parity outcome')
    _, _, gold = m.module(golden)
    if set(actual) != {n for n,(k,_,_) in gold.items() if k in {'definition','theorem'}}:
        raise ValueError('incomplete production declarations')
    # Use reference layout, but require exact production tokens in the replay.
    # Normalization permits only one-to-one fresh-name changes per declaration.
    changed = 0
    cursor = 0
    pieces = []
    for n,(_,_,block) in gold.items():
        pos = golden.find(block,cursor)
        if pos < cursor:
            raise ValueError('missing reference block')
        pieces.append(golden[cursor:pos])
        cursor = pos+len(block)
        raw = actual.get(n,block)
        if m.normalize(raw) != m.normalize(block):
            raise ValueError('production mismatch: '+n)
        rt = list(m.TOKEN.finditer(raw))
        gt = list(m.TOKEN.finditer(block))
        if len(rt)!=len(gt):
            raise ValueError('token count mismatch: '+n)
        edits=[]
        for a,b in zip(rt,gt):
            if a.group()!=b.group():
                if not (m.re.fullmatch(r'uorustBound[0-9]+',a.group()) and m.re.fullmatch(r'uorustBound[0-9]+',b.group())):
                    raise ValueError('non-fresh-name difference: '+n)
                edits.append((b.start(),b.end(),a.group()))
        for a,b,v in reversed(edits):
            block=block[:a]+v+block[b:]
        if [t.group() for t in m.TOKEN.finditer(block)] != [t.group() for t in rt]:
            raise ValueError('production tokens not preserved: '+n)
        changed+=len(edits)
        pieces.append(block)
    pieces.append(golden[cursor:])
    result=''.join(pieces)
    if any(l!=l.rstrip() for l in result.splitlines()):
        raise ValueError('trailing whitespace in replay')
    _,_,out=m.module(result)
    if list(out)!=list(gold):
        raise ValueError('declaration roster changed')
    output.write_text(result)
    print(json.dumps({'declarations':len(out),'production_terms':len(actual),'fresh_name_tokens':changed,'trailing_whitespace_lines':0,'replay_sha256':m.digest(result.encode()),'acceptance':False}))

if __name__=='__main__':
    if len(sys.argv)!=4:
        raise SystemExit('usage: parity-layout-replay.py PARSER ARCHIVE OUTPUT')
    rebuild(*map(Path,sys.argv[1:]))
