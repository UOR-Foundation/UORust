"""Exact-artifact counterfactual only; never canonical generation or admission."""
import hashlib
import re
import sys
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

def sha(data):
    return hashlib.sha256(data).hexdigest()

def file_sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

archive, root, evidence = map(Path, sys.argv[1:])
assert file_sha(archive) == "324aa0b5369bce2edd8fbef9159fa940faaf9b4d92f7ed3cacb394a1b999392b"
root.mkdir(parents=True, exist_ok=False)
with zipfile.ZipFile(archive) as z:
    expected = {name.removeprefix("./"): digest for digest, name in (line.split("  ", 1) for line in z.read("catalogue-inputs.sha256").decode().splitlines())}
    assert len(expected) == 85
    actual = {}
    with tarfile.open(fileobj=z.open("diagnostic-inputs.tar.gz"), mode="r|gz") as tar:
        for member in tar:
            if not member.name.startswith("order-catalogue/") or member.isdir():
                continue
            name = member.name.removeprefix("order-catalogue/")
            path = PurePosixPath(name)
            assert not path.is_absolute() and ".." not in path.parts and member.isfile()
            assert name in expected and name not in actual, name
            data = tar.extractfile(member).read()
            assert sha(data) == expected[name], name
            actual[name] = sha(data)
            out = root.joinpath(*path.parts)
            out.parent.mkdir(parents=True, exist_ok=True)
            out.write_bytes(data)
    assert actual == expected
p = root / "src/Behavior.lex.tex"
original = p.read_bytes()
assert sha(original) == "dc86280aa028a200558d1c8d537f5dfc7bb3e7842b77ba6ae2207b233568188e"
offset_groups = "339401,339453,339512;347773,347855;354741,354833;355424,355618,355661;355912,355978,355987;356508,356624,356662,356717,356801,356840,356895;380486,381101,381497;381854,382085,382166,382342,382369,382396,382423,382451,382476;390817,390896;393158,393244,393495,393550;394682,394748,395124;395369,395455,395706,395761;396898,396964,397340;397588,397675,397928,397983;400000,400089;400474,400563;425671,425786;430024,430121;437923,437962,438012;467588,467614;470048,470084;509524,511196,511424;548603,548620;555761,555832;560113,560184;560975,561001,561039;828672,828812;829442,829540,829569;830313,830412,830429;831236,831351;833117,833225,833271;833720,833830;834063,834160;838235,838349;838601,838677;863730,863850;864195,864225,864250;864535,864561;876420,876871,876951,877132,877564;888084,888178;975644,975730,975916,975955,976012;976507,976610,976681,976716;977262,977319;1138384,1138474,1138532;1138839,1139013,1139092,1139212,1139295;1147492,1147667,1147812,1148003,1148086;1152975,1153040;1172023,1172108;1172522,1172555,1172598;1173553,1173668;1201077,1201105,1201158;1346444,1346553,1346602,1346661;1375403,1375493;1459373,1459401,1459463;1459766,1459805,1459874;1460132,1460161"
edits = []
for i, group in enumerate(offset_groups.split(";")):
    old = b"f" if i < 53 else b"entry" if i < 55 else b"item"
    edits.extend((int(offset), old, f"uorustBound{i}".encode()) for offset in group.split(","))
assert len(edits) == 164 and len({e[0] for e in edits}) == 164
b = original
for offset, old, new in sorted(edits, reverse=True):
    assert b[offset:offset+len(old)] == old
    b = b[:offset] + new + b[offset+len(old):]
assert sha(b) == "53efd33734e5f93045018fabb5ecfaa0009fd6821e3dc6eecf55628f9706e235"
runs = [[0,653],[656,1],[658,8],[667,1],[676,1],[679,10],[691,5],[698,1],[703,2],[706,5],[714,4],[722,5],[729,1],[733,25],[759,6],[767,2],[770,9],[780,1],[785,7],[796,28],[826,3],[831,5],[837,1],[839,10],[851,2],[854,6],[862,1],[864,25],[890,6],[897,4],[902,6],[910,34],[947,6],[954,13],[968,1],[973,5],[979,3],[983,19],[1003,1],[1007,2],[1011,1],[1013,4],[1018,5],[1025,4],[1030,5],[1036,3],[1040,10],[1052,44],[1097,2],[1100,14],[1116,12],[1130,23],[1154,9],[1167,1],[1170,3],[1174,14],[1189,3],[1193,56],[1250,5],[1257,1],[1262,5],[1268,2],[1272,22],[1296,11],[1309,46],[1356,1],[1358,5],[1364,1],[1366,2],[1369,2],[1372,79],[1452,1],[1457,1],[1460,31],[1492,28],[1521,4],[1526,33],[1560,94],[1656,7],[1665,2],[1670,6],[1678,78],[1763,6],[1771,2],[1777,12],[1792,58],[1851,2],[1854,8],[1864,1],[1867,2],[1873,38],[1912,6],[1922,314],[2237,4],[2243,6],[2250,1],[2255,4],[2260,1],[2264,4],[2269,2],[2272,4],[2277,1],[2279,4],[2286,9],[2296,1],[2298,4],[2303,2],[2307,2],[2313,7],[2321,19],[2352,1],[2356,2],[2359,9],[2369,15],[2385,6],[2396,16],[2413,1],[2416,1],[2419,3],[2428,10],[2439,101],[2541,7],[2549,4],[2554,3],[2559,6],[2566,6],[2573,10],[2584,50],[653,3],[657,1],[666,1],[668,8],[677,2],[689,2],[696,2],[699,4],[705,1],[711,3],[718,4],[727,2],[730,3],[758,1],[765,2],[769,1],[779,1],[781,4],[792,4],[824,2],[829,2],[836,1],[838,1],[849,2],[853,1],[860,2],[863,1],[889,1],[896,1],[901,1],[908,2],[944,3],[953,1],[967,1],[969,4],[978,1],[982,1],[1002,1],[1004,3],[1009,2],[1012,1],[1017,1],[1023,2],[1029,1],[1035,1],[1039,1],[1050,2],[1096,1],[1099,1],[1114,2],[1128,2],[1153,1],[1163,4],[1168,2],[1173,1],[1188,1],[1192,1],[1249,1],[1255,2],[1258,4],[1267,1],[1270,2],[1294,2],[1307,2],[1355,1],[1357,1],[1363,1],[1365,1],[1368,1],[1371,1],[1451,1],[1453,4],[1458,2],[1491,1],[1520,1],[1525,1],[1559,1],[1654,2],[1663,2],[1667,3],[1676,2],[1756,7],[1769,2],[1773,4],[1789,3],[1850,1],[1853,1],[1862,2],[1865,2],[1869,4],[1911,1],[1918,4],[2236,1],[2241,2],[2249,1],[2251,4],[2259,1],[2261,3],[2268,1],[2271,1],[2276,1],[2278,1],[2283,3],[2295,1],[2297,1],[2302,1],[2305,2],[2309,4],[2320,1],[2340,12],[2353,3],[2358,1],[2368,1],[2384,1],[2391,5],[2412,1],[2414,2],[2417,2],[2422,6],[2438,1],[2548,1],[2553,1],[2565,1],[2572,1],[2540,1],[2558,1],[2557,1],[2583,1]]
perm = [i for start, count in runs for i in range(start, start+count)]
assert sorted(perm) == list(range(2634))
a = b.index(b"\\begin{semanticmodule}") + len(b"\\begin{semanticmodule}")
z = b.index(b"\\end{semanticmodule}", a)
starts = [x.start() for x in re.finditer(rb"(?m)^(?:definition|theorem|structure|inductive)\{", b[a:z])]
assert len(starts) == 2634
blocks = [b[a+x:a+y].rstrip() for x,y in zip(starts, starts[1:]+[z-a])]
out = b[:a]+b"\n\n"+b"\n\n".join(blocks[i] for i in perm)+b"\n\n"+b[z:]
assert sha(out) == "8062e9aeb3ec58f493d8a8a7331bcc782ddfde9db40c2c801723bdde377ba445"
p.write_bytes(out)
(evidence / "counterfactual.sha256").write_text(sha(out)+"  Behavior.diagnostic-combined.lex.tex\n")
(evidence / "Behavior.diagnostic-combined.lex.tex").write_bytes(out)
print("85 exact archived inputs; 164 token edits; 2634 declaration permutation; diagnostic only")
