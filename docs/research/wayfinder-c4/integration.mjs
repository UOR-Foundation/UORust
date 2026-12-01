// Research-only integration. Local committed-tree scope, no publisher or provider authentication.
// Trusted local fixture observations are NOT evidence of a real remote run.
import {execFileSync} from 'node:child_process';
import {mkdtempSync, writeFileSync, mkdirSync, chmodSync, rmSync, existsSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {decide, GENERATE_OUTPUTS, CEILINGS} from './validator.mjs';
import {inspectProvider, matchesObservation, fixture as providerFixture, CEILINGS as PROVIDER_CEILINGS} from './provider_metadata.mjs';
const adapter = fileURLToPath(new URL('./tree_evidence.py', import.meta.url));
const bytesAdapter = fileURLToPath(new URL('./artifact_bytes.py', import.meta.url));
// Python runs isolated (-I) with bytecode writes disabled (-B, PYTHONDONTWRITEBYTECODE) and finite time/output ceilings.
const PY = {env:{PATH:process.env.PATH||'/usr/bin:/bin',PYTHONDONTWRITEBYTECODE:'1',LC_ALL:'C'},timeout:60000,maxBuffer:2*1024*1024};
const refuse = reason => ({state:'REFUSED', reason, write:false});
const pyReason = err => (/ValueError: (.*)/.exec(String(err && err.stderr || '')) || [, 'malformed'])[1].slice(0, 120);
const keys = ['repo','workflow','revision','event','ref','base','run','attempt','sdk','brand','artifact','artifactDigest','outputDigest','issued'];
const oid = v => typeof v === 'string' && /^[0-9a-f]{40}$/.test(v);
const python = `import importlib.util,json,sys
spec=importlib.util.spec_from_file_location('tree_evidence',sys.argv[1])
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
repo,base,candidate=sys.argv[2:5]
if not m.OID.fullmatch(base) or not m.OID.fullmatch(candidate): raise ValueError('invalid commit')
if base!=candidate:
    header=m.git(repo,'cat-file','commit',candidate).split(b'\\n\\n',1)[0].splitlines()
    parents=[x[7:].decode('ascii') for x in header if x.startswith(b'parent ')]
    m.require(parents==[base],'candidate must be a direct single-parent child of base')
print(json.dumps(m.evidence(repo,base,candidate,set(json.loads(sys.argv[5])))))`;
export function derive(repo, base, candidate, paths) {
  if (!oid(base) || !oid(candidate) || !Array.isArray(paths) || paths.some(x=>typeof x!=='string')) throw Error('invalid inputs');
  return JSON.parse(execFileSync('python3',['-I','-B','-c',python,adapter,repo,base,candidate,JSON.stringify(paths)],{...PY,encoding:'utf8',stdio:['ignore','pipe','pipe']}));
}
export function assessLocal(repo, policy, observed, envelope, prior=[]) {
  try {
    if (!observed || !envelope || !policy || !oid(observed.candidate) || envelope.candidate!==observed.candidate) return refuse('candidate binding');
    if (Object.keys(envelope).sort().join(',')!=='candidate,manifest') return refuse('envelope shape');
    const e=derive(repo,observed.base,observed.candidate,policy.paths);
    if (e.base!==observed.base || e.candidate!==observed.candidate || e.outputDigest!==observed.outputDigest) return refuse('derived evidence binding');
    // These two flags establish committed-tree scope ONLY. All other trust flags remain fixture assumptions.
    const result=decide(policy,{...observed,diffVerified:true,inventoryVerified:true},envelope.manifest,e.files,prior);
    return {...result,scope:'LOCAL_COMMITTED_TREE_RESEARCH',candidate:e.candidate,write:false};
  } catch (_) {return refuse('local evidence acquisition or validation failed');}
}
const bytesPython = `import importlib.util,json,sys
spec=importlib.util.spec_from_file_location('artifact_bytes',sys.argv[1])
m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
print(json.dumps(m.verify_archive(sys.stdin.buffer.read(),sys.argv[2],int(sys.argv[3]),json.loads(sys.argv[4]))))`;
export function verifyBytes(archive, digest, size, expected) {
  if (!Buffer.isBuffer(archive) || typeof digest !== 'string' || !Number.isSafeInteger(size)) throw Error('invalid inputs');
  return JSON.parse(execFileSync('python3',['-I','-B','-c',bytesPython,bytesAdapter,digest,String(size),JSON.stringify(expected)],{...PY,encoding:'utf8',input:archive,stdio:['pipe','pipe','pipe']}));
}
// Joined research path: provider metadata + committed Git objects + archive bytes. The expected archive inventory is
// derived ONLY from the committed trees; the byte verifier gets the provider's exact digest AND size; repo, workflow,
// run, attempt, base, artifact id and digest are bound across adapters. The caller may not supply provider, producer,
// artifactVerified, diffVerified or inventoryVerified: they are set here from adapter results only. brandVerified
// remains a fixture assumption (no adapter). Empty payload: a no-change disposition (candidate === base, empty diff)
// requires the provider artifact to be the bare 22-byte empty ZIP (empty inventory); any other bytes are refused, and
// an empty archive never satisfies a non-empty diff. A stale base is REFUSED by provider metadata, never STALE_BASE.
const ADAPTER_SET = ['provider','producer','artifactVerified','diffVerified','inventoryVerified'];
export function assessJoined(repo, policy, providerPolicy, providerObs, archive, observed, envelope, prior=[]) {
  try {
    if (!policy || !providerPolicy || !observed || !envelope || !Buffer.isBuffer(archive)) return refuse('joined inputs');
    if (ADAPTER_SET.some(k => Object.prototype.hasOwnProperty.call(observed, k))) return refuse('caller-supplied verification flag');
    if (Object.keys(envelope).sort().join(',')!=='candidate,manifest' || !oid(observed.candidate) || envelope.candidate!==observed.candidate) return refuse('candidate binding');
    if (!Array.isArray(policy.paths) || !policy.paths.every(x => GENERATE_OUTPUTS.includes(x))) return refuse('policy outside generate allowlist');
    const meta = inspectProvider(providerPolicy, providerObs);
    if (meta.state !== 'METADATA_ELIGIBLE_BYTES_UNVERIFIED') return refuse('provider metadata: ' + meta.reason);
    if (!matchesObservation(policy, providerPolicy, meta, observed) || providerObs.currentMain!==observed.main) return refuse('cross-adapter identity');
    let e, b;
    try { e = derive(repo, observed.base, observed.candidate, policy.paths); } catch (err) { return refuse('committed evidence: ' + pyReason(err)); }
    if (e.base!==observed.base || e.candidate!==observed.candidate || e.outputDigest!==observed.outputDigest) return refuse('derived evidence binding');
    const expected = Object.fromEntries(e.files.map(r => [r.path, {sha256:r.next, size:r.bytes}]));
    if (Object.keys(expected).length !== e.files.length) return refuse('derived inventory');
    try { b = verifyBytes(archive, meta.artifactDigest, meta.size, expected); } catch (err) { return refuse('archive bytes: ' + pyReason(err)); }
    if (b.state !== 'PAYLOAD_BYTES_MATCH_EXPECTED' || b.write !== false || JSON.stringify(Object.entries(b.files).sort()) !== JSON.stringify(Object.entries(expected).sort())) return refuse('archive bytes');
    const result = decide(policy, {...observed, provider:true, producer:true, artifactVerified:true, diffVerified:true, inventoryVerified:true}, envelope.manifest, e.files, prior);
    return {...result, scope:'JOINED_SYNTHETIC_RESEARCH', candidate:e.candidate, run:meta.run, artifact:meta.artifact, write:false};
  } catch (_) {return refuse('joined evidence acquisition or validation failed');}
}
const zipPython = `import io,json,sys,zipfile,base64
rows,comment,method,year=json.loads(sys.argv[1]),base64.b64decode(sys.argv[2]),int(sys.argv[3]),int(sys.argv[4])
buf=io.BytesIO()
with zipfile.ZipFile(buf,'w',compression=method) as z:
    for name,data in rows:
        i=zipfile.ZipInfo(name,date_time=(year,1,1,0,0,0));i.create_system=3;i.external_attr=0o100644<<16;i.compress_type=method;z.writestr(i,base64.b64decode(data))
    z.comment=comment
sys.stdout.write(base64.b64encode(buf.getvalue()).decode())`;
const zip = (rows, comment=Buffer.alloc(0), method=8, year=1980) => Buffer.from(execFileSync('python3',['-I','-B','-c',zipPython,JSON.stringify(rows.map(([n,d])=>[n,Buffer.from(d).toString('base64')])),comment.toString('base64'),String(method),String(year)],{...PY,encoding:'utf8'}),'base64');
const sha256 = b => createHash('sha256').update(b).digest('hex');
function joinedSelftest(repo, git, commit, file, base, check) {
  const test=(name,got,want,why='')=>{if(why&&!String(got.reason).includes(why))throw Error(name+': wrong reason '+JSON.stringify(got));check(name,got,want)};
  const A='b'.repeat(40),D='d'.repeat(64),next=Buffer.from([2,0,254]);
  git('reset','--hard',base);file('frontier.toml',next);const candidate=commit();
  const p={id:'joined-fixture-only',repo:1,workflow:2,revision:A,sdk:D,maxAge:600,maxFiles:2,maxBytes:100,paths:['frontier.toml']};
  const e=derive(repo,base,candidate,p.paths), noop=derive(repo,base,base,p.paths);
  const good=zip([['frontier.toml',next]]), empty=zip([]);
  const prov=(archive,mut=()=>{},head=base)=>{const {p:pp,o}=providerFixture();for(const x of [o.run,o.attempt,o.jobs.jobs[0],o.artifacts.artifacts[0].workflow_run])x.head_sha=head;o.currentMain=head;o.tree.commit=head;const a=o.artifacts.artifacts[0];a.digest='sha256:'+sha256(archive);a.size_in_bytes=archive.length;mut(o,pp);return {pp,o}};
  const obs=(archive,patch={})=>({repo:1,workflow:2,revision:A,event:'schedule',ref:'refs/heads/main',base,candidate,run:3,attempt:1,sdk:D,brand:A,artifact:5,artifactDigest:sha256(archive),outputDigest:e.outputDigest,issued:Date.parse('2026-01-01T00:04:00Z')/1000,now:Date.parse('2026-01-01T00:10:00Z')/1000,main:base,brandVerified:true,...patch});
  const env=o=>({candidate:o.candidate,manifest:{...Object.fromEntries(keys.map(k=>[k,o[k]])),files:o.candidate===base?[]:e.files}});
  const J=(archive,{o=obs(archive),pv=prov(archive),pol=p,envelope=env(o),prior=[]}={})=>assessJoined(repo,pol,pv.pp,pv.o,archive,o,envelope,prior);
  test('joined positive: git-derived inventory, provider digest and size, bytes',J(good),'CANDIDATE_PLAN');
  const stored=zip([['frontier.toml',next]],Buffer.alloc(0),0);
  if(stored.equals(good))throw Error('fixture: stored and deflated archives must differ');
  test('joined same inventory, different ZIP than provider digest',J(stored,{o:obs(good),pv:prov(good)}),'REFUSED','archive bytes: archive');
  test('joined same inventory, different ZIP, provider re-described, validator digest stale',J(stored,{o:obs(good),pv:prov(stored)}),'REFUSED','cross-adapter identity');
  const redated=zip([['frontier.toml',next]],Buffer.alloc(0),8,2001);
  if(redated.length!==good.length||redated.equals(good))throw Error('fixture: re-dated archive must differ at equal size');
  test('joined same inventory, same size, different ZIP than provider digest',J(redated,{o:obs(good),pv:prov(good)}),'REFUSED','archive bytes: archive digest');
  test('joined wrong provider digest',J(good,{pv:prov(good,o=>{o.artifacts.artifacts[0].digest='sha256:'+'0'.repeat(64)})}),'REFUSED','cross-adapter identity');
  test('joined wrong provider size',J(good,{pv:prov(good,o=>{o.artifacts.artifacts[0].size_in_bytes+=1})}),'REFUSED','archive bytes: archive size');
  const wrong=zip([['frontier.toml',Buffer.from([9,9,9])]]);
  test('joined wrong file bytes vs committed tree (all digests self-consistent)',J(wrong),'REFUSED','archive bytes: file digest');
  test('joined archive with extra file',J(zip([['frontier.toml',next],['README.md','base']])),'REFUSED','archive bytes: archive inventory count');
  test('joined wrong tree hash: forged outputDigest',J(good,{o:obs(good,{outputDigest:D})}),'REFUSED','derived evidence binding');
  test('joined artifact substitution: provider artifact id differs',J(good,{pv:prov(good,o=>{o.artifacts.artifacts[0].id=6})}),'REFUSED','cross-adapter identity');
  test('joined artifact substitution: artifact from another run',J(good,{pv:prov(good,o=>{o.artifacts.artifacts[0].workflow_run.id=9})}),'REFUSED');
  test('joined repo identity mismatch',J(good,{pv:prov(good,(o,pp)=>{pp.repo=7;for(const x of [o.run,o.attempt]){x.repository.id=7;x.head_repository.id=7}const w=o.artifacts.artifacts[0].workflow_run;w.repository_id=w.head_repository_id=7})}),'REFUSED');
  test('joined wrong event',J(good,{o:obs(good,{event:'push'})}),'REFUSED','cross-adapter identity');
  test('joined wrong workflow revision',J(good,{pol:{...p,revision:'f'.repeat(40)},o:obs(good,{revision:'f'.repeat(40)})}),'REFUSED','cross-adapter identity');
  test('joined wrong issuance time',J(good,{o:obs(good,{issued:obs(good).issued-1})}),'REFUSED','cross-adapter identity');
  test('joined wrong acquisition time',J(good,{o:obs(good,{now:obs(good).now+1})}),'REFUSED','cross-adapter identity');
  test('joined run identity mismatch',J(good,{o:obs(good,{run:9})}),'REFUSED');
  test('joined attempt identity mismatch',J(good,{o:obs(good,{attempt:2})}),'REFUSED');
  test('joined base identity mismatch',J(good,{pv:prov(good,()=>{},candidate),o:obs(good,{main:candidate})}),'REFUSED');
  for(const k of ['artifactVerified','provider','diffVerified'])test('joined caller-supplied '+k+' rejected',J(good,{o:obs(good,{[k]:true})}),'REFUSED');
  const differential=zip([['frontier.toml','evil']],good);
  test('joined parser differential: evil entry, good ZIP in comment',J(differential),'REFUSED','archive bytes: truncated end record or unaccounted suffix');
  const stale=prov(differential,o=>{o.currentMain='f'.repeat(40)});
  test('joined malformed and stale',J(differential,{pv:stale,o:obs(differential,{main:'f'.repeat(40)})}),'REFUSED');
  test('joined well-formed stale is refused, never a plan',J(good,{pv:prov(good,o=>{o.currentMain='f'.repeat(40)}),o:obs(good,{main:'f'.repeat(40)})}),'REFUSED');
  const nc=a=>obs(a,{candidate:base,outputDigest:noop.outputDigest});
  test('joined legitimate no-change: empty diff and bare empty ZIP',J(empty,{o:nc(empty)}),'NO_CHANGE');
  test('joined no-change with non-empty archive',J(good,{o:nc(good)}),'REFUSED','archive bytes: archive inventory count');
  test('joined change with empty archive',J(empty),'REFUSED','archive bytes: archive inventory count');
  for(const [name,path,bytes] of [['lock file','template.lock','x'],['workflow','.github/workflows/core.yml','x'],['source file','crates/x/src/lib.rs','x'],['case alias','Frontier.toml','x']]){
    git('reset','--hard',base);if(path.includes('/'))mkdirSync(join(repo,path.slice(0,path.lastIndexOf('/'))),{recursive:true});file('frontier.toml',next);file(path,bytes);const c=commit();
    test('joined committed '+name+' substitution',J(good,{o:obs(good,{candidate:c})}),'REFUSED','committed evidence: unauthorized path');
  }
  test('joined policy outside allowlist',J(good,{pol:{...p,paths:['frontier.toml','template.lock']}}),'REFUSED');
  const pyConst=JSON.parse(execFileSync('python3',['-I','-B','-c',`import importlib.util,json,sys
def load(n,f):
    s=importlib.util.spec_from_file_location(n,f);m=importlib.util.module_from_spec(s);s.loader.exec_module(m);return m
a,t=load('a',sys.argv[1]),load('t',sys.argv[2])
print(json.dumps([a.MAX_FILES,a.MAX_TOTAL,a.MAX_ARCHIVE,t.MAX_CHANGES,t.MAX_TOTAL]))`,bytesAdapter,adapter],{...PY,encoding:'utf8'}));
  const consistent=pyConst[0]===CEILINGS.maxFiles&&pyConst[3]===CEILINGS.maxFiles&&pyConst[1]===CEILINGS.maxBytes&&pyConst[4]===CEILINGS.maxBytes&&pyConst[2]===PROVIDER_CEILINGS.maxBytes&&CEILINGS.maxAge*1000===PROVIDER_CEILINGS.maxAgeMs&&Object.values({...CEILINGS,...PROVIDER_CEILINGS}).every(Number.isSafeInteger);
  test('finite hard ceilings consistent across adapters',consistent?{state:'CONSISTENT',write:false}:{state:'INCONSISTENT',write:false},'CONSISTENT');
}
function selftest(){
  const repo=mkdtempSync(join(tmpdir(),'uor-c4-integration-'));
  const env={PATH:process.env.PATH,HOME:repo,GIT_CONFIG_NOSYSTEM:'1',GIT_CONFIG_GLOBAL:'/dev/null',LC_ALL:'C'};
  const git=(...args)=>execFileSync('git',['-C',repo,'-c','core.hooksPath=/dev/null',...args],{env,encoding:'utf8',stdio:['ignore','pipe','pipe']}).trim();
  const commit=()=>{git('add','-A');git('commit','-qm','fixture');return git('rev-parse','HEAD')};
  const file=(name,bytes)=>writeFileSync(join(repo,name),bytes);
  const A='a'.repeat(40),D='d'.repeat(64),E='e'.repeat(64);
  let n=0;
  const test=(name,got,want)=>{if(got.state!==want||got.write!==false)throw Error(name+': '+JSON.stringify(got));n++;console.log('PASS '+name)};
  try{
    git('init','-q');git('config','user.name','fixture');git('config','user.email','fixture@example.invalid');git('config','core.filemode','true');
    file('frontier.toml',Buffer.from([1,0,255]));file('README.md','base');const base=commit();
    file('frontier.toml',Buffer.from([2,0,254]));const candidate=commit();
    const p={id:'local-fixture-only',repo:1,workflow:2,revision:A,sdk:D,maxAge:100,maxFiles:2,maxBytes:100,paths:['frontier.toml']};
    const e=derive(repo,base,candidate,p.paths);
    const o={repo:1,workflow:2,revision:A,event:'schedule',ref:'refs/heads/main',base,candidate,run:3,attempt:1,sdk:D,brand:A,artifact:4,artifactDigest:E,outputDigest:e.outputDigest,issued:100,now:150,main:base,provider:true,producer:true,artifactVerified:true,brandVerified:true};
    const claim=(obs=o,files=e.files)=>({candidate:obs.candidate,manifest:{...Object.fromEntries(keys.map(k=>[k,obs[k]])),files}});
    const run=(obs=o,c=claim(obs),prior=[])=>assessLocal(repo,p,obs,c,prior);
    const plan=run();test('real binary blob candidate',plan,'CANDIDATE_PLAN');
    test('missing provider trust',run({...o,provider:false}),'REFUSED');
    test('candidate substitution',run(o,{...claim(),candidate:base}),'REFUSED');
    test('stale main',run({...o,main:candidate}),'STALE_BASE');
    const stale={...o,main:candidate};
    test('stale malformed claim',run(stale,claim(stale,[{...e.files[0],path:'../../.git/config'}])),'REFUSED');
    test('manifest digest forged',run(o,{...claim(),manifest:{...claim().manifest,outputDigest:D}}),'REFUSED');
    test('both declared digests forged',run({...o,outputDigest:D}),'REFUSED');
    test('blob hash forged',run(o,claim(o,[{...e.files[0],next:D}])),'REFUSED');
    test('changed file omitted',run(o,claim(o,[])),'REFUSED');
    test('duplicate manifest row',run(o,claim(o,[e.files[0],e.files[0]])),'REFUSED');
    test('bad envelope',run(o,{...claim(),extra:true}),'REFUSED');
    test('same existing candidate',run(o,claim(),[{verified:true,repo:1,head:candidate,base,state:'OPEN',key:plan.key,outputDigest:e.outputDigest}]),'ALREADY_OPEN');
    const noop=derive(repo,base,base,p.paths),same={...o,candidate:base,outputDigest:noop.outputDigest};
    test('actual no-op tree',run(same,claim(same,[])),'NO_CHANGE');
    file('frontier.toml','next');const grandchild=commit();
    test('non-direct descendant',run({...o,candidate:grandchild}),'REFUSED');
    git('reset','--hard',base);file('frontier.toml','next');file('README.md','unauthorized');const hidden=commit();
    test('unauthorized committed change',run({...o,candidate:hidden}),'REFUSED');
    git('reset','--hard',base);mkdirSync(join(repo,'.github','workflows'),{recursive:true});file('.github/workflows/new.yml','unauthorized');const workflow=commit();
    test('workflow addition',run({...o,candidate:workflow}),'REFUSED');
    git('reset','--hard',base);chmodSync(join(repo,'frontier.toml'),0o755);const executable=commit();
    test('mode substitution',run({...o,candidate:executable}),'REFUSED');
    test('unknown Git object',run({...o,candidate:'0'.repeat(40)}),'REFUSED');
    joinedSelftest(repo,git,commit,file,base,test);
    const cache=fileURLToPath(new URL('./__pycache__',import.meta.url));
    test('fixture harness wrote no Python bytecode',existsSync(cache)?{state:'BYTECODE_WRITTEN',write:false}:{state:'NO_BYTECODE',write:false},'NO_BYTECODE');
    return n;
  }finally{rmSync(repo,{recursive:true,force:true})}
}
if(process.argv[1] && fileURLToPath(import.meta.url)===process.argv[1]) console.log(`${selftest()} integration controls passed`);
