"""Separate the exact retained integer closure; diagnostic only."""
import json
import shutil
import sys
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parent))
from split_trial import closure, parse, need, sha

trial, out = map(Path, sys.argv[1:])
source = (trial / 'src/Behavior.lex.tex').read_text()
_, blocks, _ = parse(source)
need(len(blocks) == 165, 'original roster changed')
arithmetic = [n for n,b in blocks.items() if b[0] not in ('structure','inductive') and n.startswith(('mirIntegerCarrier','mirSignedSource','holds_testItemStep','testItemStep'))]
need(len(arithmetic) == 14, 'arithmetic root count changed')
whole, whole_kept = closure(source, arithmetic)
need(sha(whole.encode()) == '153c0cb6c9ffa07ef3c212bcd848c5f6987ffe5a77d4004d6864f450cf070543', 'prior integer closure identity changed')
groups = {
    'carrier': [n for n in arithmetic if n.startswith('mirIntegerCarrier')],
    'signed': [n for n in arithmetic if n.startswith('mirSignedSource')],
    'step': [n for n in arithmetic if n.startswith(('holds_testItemStep','testItemStep'))],
}
need([len(v) for v in groups.values()] == [8,1,5], 'root split changed')
need(set().union(*map(set,groups.values())) == set(arithmetic), 'root coverage lost')
original = {p.relative_to(trial).as_posix():sha(p.read_bytes()) for p in trial.rglob('*') if p.is_file()}
need(len(original) == 84, 'input roster changed')
out.mkdir(parents=True, exist_ok=False)
evidence = []
for group, roots in groups.items():
    result, kept = closure(source, roots)
    dest = out/group
    shutil.copytree(trial, dest)
    (dest/'src/Behavior.lex.tex').write_text(result)
    actual = {p.relative_to(dest).as_posix():sha(p.read_bytes()) for p in dest.rglob('*') if p.is_file()}
    need(actual.keys() == original.keys() and {n for n in actual if actual[n] != original[n]} == {'src/Behavior.lex.tex'}, 'unexpected input drift')
    evidence.append({'group':group,'roots':roots,'retained':sorted(kept),'declarations':len(kept),'theorems':sum(blocks[n][0]=='theorem' for n in kept),'behavior_sha256':actual['src/Behavior.lex.tex']})
need(set().union(*(set(e['retained']) for e in evidence)) == whole_kept, 'closure coverage lost')
need(len({e['behavior_sha256'] for e in evidence}) == 3, 'redundant partitions')
(out/'split.json').write_text(json.dumps(evidence,indent=2)+'\n')
print(json.dumps(evidence,indent=2))
