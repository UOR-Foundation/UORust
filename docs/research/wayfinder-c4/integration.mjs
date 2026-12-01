// Research-only integration. Local committed-tree scope, no publisher or provider authentication.
// Trusted local fixture observations are NOT evidence of a real remote run.
import {execFileSync} from 'node:child_process';
import {mkdtempSync, writeFileSync, mkdirSync, chmodSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {decide} from './validator.mjs';
const adapter = fileURLToPath(new URL('./tree_evidence.py', import.meta.url));
const refuse = reason => ({state:'REFUSED', reason, write:false});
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
  return JSON.parse(execFileSync('python3',['-I','-c',python,adapter,repo,base,candidate,JSON.stringify(paths)],{encoding:'utf8',timeout:60000,maxBuffer:2*1024*1024,stdio:['ignore','pipe','pipe']}));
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
    return n;
  }finally{rmSync(repo,{recursive:true,force:true})}
}
if(process.argv[1] && fileURLToPath(import.meta.url)===process.argv[1]) console.log(`${selftest()} integration controls passed`);
