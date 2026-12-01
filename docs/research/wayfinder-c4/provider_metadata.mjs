import {fileURLToPath} from "node:url";
// Research-only metadata screening. Inputs MUST originate in independently authenticated provider readbacks; this module does not authenticate transport or fetch bytes. First attempt only. No writes, token or publication authority.
// Authoritative fields: run/attempt id, repository.id, head_repository.id, workflow_id, path, head_branch, event, head_sha, run_attempt,
// status, conclusion; job id/run_id/run_attempt/head_sha and each step's numeric `number`, name, status and conclusion; artifact id/name/digest/size/workflow_run.
// Redundant, non-authoritative fields are never trusted alone. When supplied and meaningfully comparable they must agree, else REFUSED:
// head_commit.id (= head_sha), repository.full_name and head_repository.full_name (= the policy's pinned repoName for repository.id),
// job head_branch (= main). Display-only names/URLs are not compared; step timestamps are causal evidence.
// The policy must be selected by an independent trusted authority; no live route is approved here.
// The named generator and upload steps identify the artifact-producing interval.
// policy.steps is the job's COMPLETE pinned step sequence (setup and post steps included): step i must carry number i+1, in array order.
const CEILINGS=Object.freeze({maxBytes:8*1024*1024,maxAgeMs:24*60*60*1000});
function inspectProvider(p,o){
 try {
 const fail=reason=>({state:"REFUSED",reason,write:false});
 const oid=v=>typeof v==="string"&&/^[0-9a-f]{40}$/.test(v);
 const id=v=>Number.isSafeInteger(v)&&v>0;
 const sha=v=>typeof v==="string"&&/^sha256:[0-9a-f]{64}$/.test(v);
 const time=v=>{if(typeof v!=="string"||!/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(v))return NaN;const t=Date.parse(v);return Number.isFinite(t)&&new Date(t).toISOString()===v.replace("Z",".000Z")?t:NaN};
 const uniqueStrings=v=>Array.isArray(v)&&v.length>0&&v.every(x=>typeof x==="string"&&x.length>0&&x.length<=240)&&new Set(v).size===v.length;
 if(!p||typeof p!=="object"||Array.isArray(p)||Object.keys(p).sort().join("|")!=="artifact|events|generateStep|job|maxAgeMs|maxBytes|path|repo|repoName|steps|uploadStep|workflow|workflowBlob"||typeof p.repoName!=="string"||!/^[A-Za-z0-9_.-]{1,100}\/[A-Za-z0-9_.-]{1,100}$/.test(p.repoName)||!uniqueStrings(p.events)||!p.events.every(x=>["schedule","push","workflow_dispatch"].includes(x))||!uniqueStrings(p.steps)||p.steps.indexOf(p.generateStep)<0||p.steps.indexOf(p.uploadStep)<=p.steps.indexOf(p.generateStep)||typeof p.path!=="string"||!/^\.github\/workflows\/[A-Za-z0-9_.-]+\.ya?ml$/.test(p.path)||typeof p.job!=="string"||!p.job||typeof p.artifact!=="string"||!p.artifact)return fail("invalid policy");
 if(!p||!o||!id(p.repo)||!id(p.workflow)||!oid(p.workflowBlob)||!id(p.maxBytes)||!id(p.maxAgeMs)||p.maxBytes>CEILINGS.maxBytes||p.maxAgeMs>CEILINGS.maxAgeMs||!oid(o.currentMain)||!id(o.requestedRun)||!Number.isSafeInteger(o.now))return fail("invalid trusted inputs");
 const {run:r,attempt:a,jobs:j,artifacts:ar,tree:t}=o;
 if(!r||!a||!j||!ar||!t||r.id!==o.requestedRun||a.id!==r.id)return fail("missing run binding");
 // First attempt only: provider artifact metadata has no attempt identity.
 for(const x of [r,a]){
  if(x.repository?.id!==p.repo||x.head_repository?.id!==p.repo||x.workflow_id!==p.workflow||x.path!==p.path||x.head_branch!=="main"||!p.events.includes(x.event)||x.event!==r.event||x.run_attempt!==1||!oid(x.head_sha)||x.head_sha!==r.head_sha||x.status!=="completed"||x.conclusion!=="success")return fail("run identity, attempt or success");
  if((x.head_commit!==undefined&&x.head_commit?.id!==x.head_sha)||(x.repository.full_name!==undefined&&x.repository.full_name!==p.repoName)||(x.head_repository.full_name!==undefined&&x.head_repository.full_name!==p.repoName))return fail("redundant run field conflicts with authoritative identity");
 }
 if(r.head_sha!==o.currentMain)return fail("stale base");
 if(t.truncated!==false||!Array.isArray(t.tree)||t.commit!==r.head_sha)return fail("incomplete workflow tree binding");
 const workflows=t.tree.filter(x=>x.path===p.path);
 if(workflows.length!==1||workflows[0].type!=="blob"||workflows[0].mode!=="100644"||workflows[0].sha!==p.workflowBlob)return fail("wrong producer workflow blob");
 if(!Array.isArray(j.jobs)||j.total_count!==j.jobs.length||j.jobs.length!==1)return fail("unexpected or incomplete job inventory");
 const job=j.jobs[0];
 if(!id(job.id)||job.name!==p.job||job.run_id!==r.id||job.run_attempt!==1||job.head_sha!==r.head_sha||job.status!=="completed"||job.conclusion!=="success"||!Array.isArray(job.steps)||(job.head_branch!==undefined&&job.head_branch!=="main"))return fail("producer job");
 // Exact pinned sequence: unique numeric identities 1..n in order; no duplicate, reordered, missing or intervening step.
 if(job.steps.length!==p.steps.length||!job.steps.every((s,i)=>s&&s.number===i+1&&s.name===p.steps[i]&&s.status==="completed"&&s.conclusion==="success"))return fail("required step sequence");
 if(!Array.isArray(ar.artifacts)||ar.total_count!==ar.artifacts.length||ar.artifacts.length!==1)return fail("unexpected or incomplete artifact inventory");
 const x=ar.artifacts[0],w=x.workflow_run;
 if(x.name!==p.artifact||!id(x.id)||x.expired!==false||!id(x.size_in_bytes)||x.size_in_bytes>p.maxBytes||!sha(x.digest)||!w||w.id!==r.id||w.repository_id!==p.repo||w.head_repository_id!==p.repo||w.head_branch!=="main"||w.head_sha!==r.head_sha)return fail("artifact binding");
 const started=time(job.started_at),ended=time(job.completed_at),created=time(x.created_at),updated=time(x.updated_at),expires=time(x.expires_at);
 // Seconds-resolution timestamps may tie; reversed or overlapping steps are not accepted by this narrow profile.
 let previous=started;
 for(const step of job.steps){
  const begin=time(step.started_at),finish=time(step.completed_at);
  if(![previous,begin,finish,ended].every(Number.isFinite)||begin<previous||finish<begin||finish>ended)return fail("step chronology");
  previous=finish;
 }
 const upload=job.steps[p.steps.indexOf(p.uploadStep)];
 if(created<time(upload.started_at)||created>time(upload.completed_at))return fail("artifact creation outside upload");
 // Optional provider run/attempt timestamps, when present, must contain the job interval.
 for(const run of [r,a]){
  for(const k of ["created_at","run_started_at"]){if(run[k]!==undefined&&(!Number.isFinite(time(run[k]))||time(run[k])>started))return fail("run chronology");}
  if(run.updated_at!==undefined&&(!Number.isFinite(time(run.updated_at))||time(run.updated_at)<ended||time(run.updated_at)>o.now))return fail("run chronology");
 }
 if(![started,ended,created,updated,expires].every(Number.isFinite)||started>created||created>updated||updated>ended||ended>o.now||expires<=o.now||o.now-created>p.maxAgeMs)return fail("artifact freshness");
 return {state:"METADATA_ELIGIBLE_BYTES_UNVERIFIED",write:false,repo:p.repo,run:r.id,attempt:1,job:job.id,base:r.head_sha,artifact:x.id,artifactDigest:x.digest,size:x.size_in_bytes,event:r.event,workflowBlob:p.workflowBlob,createdMs:created,updatedMs:updated,observedMs:o.now};
 } catch (_) {return {state:"REFUSED",reason:"malformed provider evidence",write:false};}
}
// The joined revision is the provider-bound workflow blob. Issuance is the artifact creation second;
// acquisition time is the independently supplied metadata clock. Not transport authentication or route approval.
function matchesObservation(policy, providerPolicy, meta, observed) {
 try {
  return meta.state==="METADATA_ELIGIBLE_BYTES_UNVERIFIED"&&
   providerPolicy.repo===policy.repo&&providerPolicy.workflow===policy.workflow&&
   meta.repo===observed.repo&&meta.run===observed.run&&meta.attempt===observed.attempt&&
   meta.base===observed.base&&meta.base===observed.main&&meta.artifact===observed.artifact&&
   meta.artifactDigest==="sha256:"+observed.artifactDigest&&meta.event===observed.event&&
   meta.workflowBlob===policy.revision&&meta.workflowBlob===observed.revision&&
   Number.isSafeInteger(observed.issued)&&Number.isSafeInteger(observed.now)&&
   Number.isSafeInteger(meta.createdMs)&&Number.isSafeInteger(meta.observedMs)&&
   observed.issued===Math.floor(meta.createdMs/1000)&&observed.now===Math.floor(meta.observedMs/1000);
 } catch (_) {return false;}
}
// Synthetic fixture shaped like a provider jobs readback (setup and post steps included). NOT measured production output.
const CHECKOUT="actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1",UPLOAD="actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9";
const STEPS=["Set up job","Run "+CHECKOUT,"generate","upload","Post Run "+CHECKOUT,"Complete job"];
function fixture(){
 const base="a".repeat(40),blob="b".repeat(40),repo=1,workflow=2,run=3;
 const p={repo,repoName:"synthetic-owner/synthetic-repo",workflow,workflowBlob:blob,path:".github/workflows/research.yml",job:"producer",steps:STEPS,generateStep:"generate",uploadStep:"upload",artifact:"candidate",events:["schedule","push","workflow_dispatch"],maxBytes:1024,maxAgeMs:3600000};
 const r={id:run,repository:{id:repo},head_repository:{id:repo},workflow_id:workflow,path:p.path,head_branch:"main",event:"schedule",head_sha:base,run_attempt:1,status:"completed",conclusion:"success"};
 const steps=STEPS.map((name,i)=>({name,status:"completed",conclusion:"success",number:i+1,started_at:"2026-01-01T00:0"+i+":00Z",completed_at:"2026-01-01T00:0"+Math.min(i+1,5)+":00Z"}));
 return {p,o:{currentMain:base,requestedRun:run,now:Date.parse("2026-01-01T00:10:00Z"),run:r,attempt:{...r},tree:{commit:base,truncated:false,tree:[{path:p.path,type:"blob",mode:"100644",sha:blob}]},jobs:{total_count:1,jobs:[{id:4,name:p.job,run_id:run,run_attempt:1,head_sha:base,status:"completed",conclusion:"success",steps,started_at:"2026-01-01T00:00:00Z",completed_at:"2026-01-01T00:05:00Z"}]},artifacts:{total_count:1,artifacts:[{id:5,name:p.artifact,expired:false,size_in_bytes:20,digest:"sha256:"+"c".repeat(64),created_at:"2026-01-01T00:04:00Z",updated_at:"2026-01-01T00:04:00Z",expires_at:"2026-01-02T00:04:00Z",workflow_run:{id:run,repository_id:repo,head_repository_id:repo,head_branch:"main",head_sha:base}}]}}};
}
function selftest(){
 let n=0;const {p,o}=fixture();
 const test=(name,mutate,want="REFUSED")=>{const x=JSON.parse(JSON.stringify(o));mutate(x);const got=inspectProvider(p,x);if(got.state!==want||got.write!==false)throw Error(name+JSON.stringify(got));n++};
 test("positive",()=>{},"METADATA_ELIGIBLE_BYTES_UNVERIFIED");
 test("failed producer",x=>x.run.conclusion="failure");
 test("rerun",x=>x.run.run_attempt=2);
 test("attempt mismatch",x=>x.attempt.run_attempt=2);
 test("wrong repo",x=>x.run.repository.id=99);
 test("fork",x=>x.run.head_repository.id=99);
 test("wrong workflow",x=>x.run.workflow_id=99);
 test("wrong path",x=>x.run.path=".github/workflows/other.yml");
 test("branch",x=>x.run.head_branch="fork");
 test("event",x=>x.run.event="pull_request_target");
 test("in progress",x=>x.run.status="in_progress");
 test("stale main",x=>x.currentMain="f".repeat(40));
 test("tree mismatch",x=>x.tree.commit="f".repeat(40));
 test("truncated tree",x=>x.tree.truncated=true);
 test("changed workflow",x=>x.tree.tree[0].sha="f".repeat(40));
 test("duplicate workflow",x=>x.tree.tree.push(x.tree.tree[0]));
 test("missing jobs",x=>x.jobs.total_count=2);
 test("wrong job attempt",x=>x.jobs.jobs[0].run_attempt=2);
 test("failed job",x=>x.jobs.jobs[0].conclusion="failure");
 test("failed writer",x=>x.jobs.jobs[0].steps[0].conclusion="failure");
 test("missing upload",x=>x.jobs.jobs[0].steps.pop());
 test("missing artifacts",x=>x.artifacts.total_count=2);
 test("wrong artifact",x=>x.artifacts.artifacts[0].name="shadow");
 test("artifact fork",x=>x.artifacts.artifacts[0].workflow_run.head_repository_id=99);
 test("wrong artifact run",x=>x.artifacts.artifacts[0].workflow_run.id=99);
 test("bad digest",x=>x.artifacts.artifacts[0].digest="bad");
 test("oversize",x=>x.artifacts.artifacts[0].size_in_bytes=1025);
 test("expired",x=>x.artifacts.artifacts[0].expired=true);
 test("wrong creation",x=>x.artifacts.artifacts[0].created_at="2025-01-01T00:00:00Z");
 test("post-job update",x=>x.artifacts.artifacts[0].updated_at="2026-01-01T00:06:00Z");
 test("expired by clock",x=>x.now=Date.parse("2026-01-03T00:00:00Z"));
 test("invalid date",x=>x.artifacts.artifacts[0].expires_at="invalid");
 for(const patch of [{events:"schedule,push"},{steps:"generate"},{steps:[]},{steps:["generate","generate"]},{events:["pull_request_target"]},{maxAgeMs:undefined},{maxBytes:0},{extra:true}]){
  const got=inspectProvider({...p,...patch},o);if(got.state!=="REFUSED"||got.write!==false)throw Error("bad policy "+JSON.stringify(patch));n++;
 }
 // Isolate the policy guard: the actual fixture event is allowed in the mixed list.
 for(const forbidden of ["pull_request_target","pull_request","repository_dispatch"]){
  const got=inspectProvider({...p,events:["schedule",forbidden]},o);
  if(got.state!=="REFUSED"||got.reason!=="invalid policy"||got.write!==false)throw Error("mixed forbidden event "+forbidden+": "+JSON.stringify(got));n++;
 }
 test("malformed job",x=>x.jobs.jobs[0]=null);
 test("impossible date",x=>x.artifacts.artifacts[0].expires_at="2026-02-30T00:04:00Z");
 // --- A2/A4 controls (added) ---
 const names=[];const ctl=(name,mutate,want="REFUSED")=>{test(name,mutate,want);names.push(name)};
 const renumber=x=>x.jobs.jobs[0].steps.forEach((s,i)=>s.number=i+1);
 const step=x=>name=>x.jobs.jobs[0].steps.find(s=>s.name===name);
 ctl("realistic positive with consistent redundant fields",x=>{x.run.head_commit={id:x.run.head_sha};x.run.repository.full_name=p.repoName;x.run.head_repository.full_name=p.repoName;x.attempt.head_commit={id:x.run.head_sha};x.jobs.jobs[0].head_branch="main"},"METADATA_ELIGIBLE_BYTES_UNVERIFIED");
 ctl("upload (number 1) before generate (number 2), two-step job",x=>{x.jobs.jobs[0].steps=[{name:"upload",status:"completed",conclusion:"success",number:1},{name:"generate",status:"completed",conclusion:"success",number:2}]});
 ctl("upload listed and numbered before generate",x=>{const s=x.jobs.jobs[0].steps;[s[2],s[3]]=[s[3],s[2]];renumber(x)});
 ctl("upload numbered before generate in listed order",x=>{step(x)("generate").number=4;step(x)("upload").number=3});
 ctl("duplicate step number",x=>{step(x)("upload").number=3});
 ctl("non-integer step number",x=>{step(x)("upload").number="4"});
 ctl("unexpected step between generate and upload",x=>{x.jobs.jobs[0].steps.splice(3,0,{name:"overwrite",status:"completed",conclusion:"success"});renumber(x)});
 ctl("extra unlisted step after upload",x=>{x.jobs.jobs[0].steps.splice(4,0,{name:"overwrite",status:"completed",conclusion:"success"});renumber(x)});
 ctl("extra trailing step",x=>{x.jobs.jobs[0].steps.push({name:"Complete job",status:"completed",conclusion:"success",number:7})});
 ctl("generate step failed",x=>{step(x)("generate").conclusion="failure"});
 ctl("upload step missing (renumbered)",x=>{x.jobs.jobs[0].steps.splice(3,1);renumber(x)});
 ctl("pinned step skipped",x=>{step(x)("upload").conclusion="skipped"});
 ctl("pinned step still in progress",x=>{step(x)("upload").status="in_progress"});
 ctl("run head_commit.id conflicts with head_sha",x=>{x.run.head_commit={id:"f".repeat(40)}});
 ctl("attempt head_commit.id conflicts with head_sha",x=>{x.attempt.head_commit={id:"f".repeat(40)}});
 ctl("malformed head_commit",x=>{x.run.head_commit=null});
 ctl("repository.full_name conflicts with repository.id",x=>{x.run.repository.full_name="evil/fork"});
 ctl("head_repository.full_name conflicts",x=>{x.attempt.head_repository.full_name="evil/fork"});
 ctl("job head_branch conflicts",x=>{x.jobs.jobs[0].head_branch="fork"});
 for(const patch of [{maxBytes:CEILINGS.maxBytes+1},{maxAgeMs:CEILINGS.maxAgeMs+1},{maxAgeMs:Number.MAX_SAFE_INTEGER},{repoName:null},{repoName:"no-slash"},{steps:["generate","upload"]}]){
  const name="bad policy "+JSON.stringify(patch)+(patch.steps?" (subset of pinned sequence)":"");
  const got=inspectProvider({...p,...patch},o);if(got.state!=="REFUSED"||got.write!==false)throw Error(name);n++;names.push(name);
 }
 ctl("artifact before upload",x=>{x.artifacts.artifacts[0].created_at="2026-01-01T00:01:00Z";x.artifacts.artifacts[0].updated_at="2026-01-01T00:01:00Z"});
 ctl("artifact after upload",x=>{x.artifacts.artifacts[0].created_at="2026-01-01T00:05:00Z";x.artifacts.artifacts[0].updated_at="2026-01-01T00:05:00Z"});
 ctl("reversed step time",x=>{x.jobs.jobs[0].steps[2].started_at="2026-01-01T00:04:00Z"});
 ctl("overlap",x=>{x.jobs.jobs[0].steps[3].started_at="2026-01-01T00:02:00Z"});
 ctl("missing step timestamp",x=>{delete x.jobs.jobs[0].steps[3].started_at});
 ctl("invalid step timestamp",x=>{x.jobs.jobs[0].steps[3].completed_at="2026-02-30T00:04:00Z"});
 ctl("step beyond job",x=>{x.jobs.jobs[0].steps[5].completed_at="2026-01-01T00:06:00Z"});
 ctl("run starts after job",x=>{x.run.run_started_at="2026-01-01T00:01:00Z"});
 ctl("attempt updated before job end",x=>{x.attempt.updated_at="2026-01-01T00:04:00Z"});
 ctl("equal boundary seconds",x=>{x.artifacts.artifacts[0].created_at="2026-01-01T00:03:00Z"},"METADATA_ELIGIBLE_BYTES_UNVERIFIED");
 ctl("consistent run chronology",x=>{for(const z of [x.run,x.attempt]){z.created_at="2025-12-31T23:59:00Z";z.run_started_at="2026-01-01T00:00:00Z";z.updated_at="2026-01-01T00:05:00Z"}},"METADATA_ELIGIBLE_BYTES_UNVERIFIED");
 for(const patch of [{generateStep:"missing"},{uploadStep:"missing"},{generateStep:"upload",uploadStep:"generate"},{uploadStep:"generate"}]){
  const got=inspectProvider({...p,...patch},o);if(got.state!=="REFUSED"||got.reason!=="invalid policy"||got.write!==false)throw Error("bad producer step "+JSON.stringify(patch)+": "+JSON.stringify(got));n++;
 }
 const m=inspectProvider(p,o), policy={repo:p.repo,workflow:p.workflow,revision:p.workflowBlob};
 const observed={repo:m.repo,run:m.run,attempt:m.attempt,base:m.base,main:m.base,artifact:m.artifact,artifactDigest:m.artifactDigest.slice(7),event:m.event,revision:m.workflowBlob,issued:Math.floor(m.createdMs/1000),now:Math.floor(m.observedMs/1000)};
 if(!matchesObservation(policy,p,m,observed))throw Error("joined metadata positive");n++;
 for(const patch of [{event:"push"},{revision:"f".repeat(40)},{issued:observed.issued-1},{now:observed.now+1},{main:"f".repeat(40)},{run:99},{artifactDigest:"f".repeat(64)}]){
  if(matchesObservation(policy,p,m,{...observed,...patch}))throw Error("joined metadata accepted "+JSON.stringify(patch));n++;
 }
 if(matchesObservation({...policy,revision:"f".repeat(40)},p,m,observed))throw Error("wrong policy revision");n++;
 if(matchesObservation(policy,p,{...m,state:"REFUSED"},observed))throw Error("refused metadata accepted");n++;
 for(const name of names)console.log("PASS "+name);
 return n;
}
if(process.argv[1]&&fileURLToPath(import.meta.url)===process.argv[1])console.log(`${selftest()} synthetic metadata controls passed`);
export {inspectProvider,matchesObservation,selftest,fixture,CEILINGS};
