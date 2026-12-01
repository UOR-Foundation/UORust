// Research-only metadata screening. Inputs MUST originate in independently authenticated provider readbacks; this module does not authenticate transport or fetch bytes. First attempt only. No writes, token or publication authority.
function inspectProvider(p,o){
 try {
 const fail=reason=>({state:"REFUSED",reason,write:false});
 const oid=v=>typeof v==="string"&&/^[0-9a-f]{40}$/.test(v);
 const id=v=>Number.isSafeInteger(v)&&v>0;
 const sha=v=>typeof v==="string"&&/^sha256:[0-9a-f]{64}$/.test(v);
 const time=v=>{if(typeof v!=="string"||!/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\dZ$/.test(v))return NaN;const t=Date.parse(v);return Number.isFinite(t)&&new Date(t).toISOString()===v.replace("Z",".000Z")?t:NaN};
 const uniqueStrings=v=>Array.isArray(v)&&v.length>0&&v.every(x=>typeof x==="string"&&x.length>0&&x.length<=240)&&new Set(v).size===v.length;
 if(!p||typeof p!=="object"||Array.isArray(p)||Object.keys(p).sort().join("|")!=="artifact|events|job|maxAgeMs|maxBytes|path|repo|steps|workflow|workflowBlob"||!uniqueStrings(p.events)||!p.events.every(x=>["schedule","push","workflow_dispatch"].includes(x))||!uniqueStrings(p.steps)||typeof p.path!=="string"||!/^\.github\/workflows\/[A-Za-z0-9_.-]+\.ya?ml$/.test(p.path)||typeof p.job!=="string"||!p.job||typeof p.artifact!=="string"||!p.artifact)return fail("invalid policy");
 if(!p||!o||!id(p.repo)||!id(p.workflow)||!oid(p.workflowBlob)||!id(p.maxBytes)||!id(p.maxAgeMs)||!oid(o.currentMain)||!id(o.requestedRun)||!Number.isSafeInteger(o.now))return fail("invalid trusted inputs");
 const {run:r,attempt:a,jobs:j,artifacts:ar,tree:t}=o;
 if(!r||!a||!j||!ar||!t||r.id!==o.requestedRun||a.id!==r.id)return fail("missing run binding");
 // First attempt only: provider artifact metadata has no attempt identity.
 for(const x of [r,a]){
  if(x.repository?.id!==p.repo||x.head_repository?.id!==p.repo||x.workflow_id!==p.workflow||x.path!==p.path||x.head_branch!=="main"||!p.events.includes(x.event)||x.event!==r.event||x.run_attempt!==1||!oid(x.head_sha)||x.head_sha!==r.head_sha||x.status!=="completed"||x.conclusion!=="success")return fail("run identity, attempt or success");
 }
 if(r.head_sha!==o.currentMain)return fail("stale base");
 if(t.truncated!==false||!Array.isArray(t.tree)||t.commit!==r.head_sha)return fail("incomplete workflow tree binding");
 const workflows=t.tree.filter(x=>x.path===p.path);
 if(workflows.length!==1||workflows[0].type!=="blob"||workflows[0].mode!=="100644"||workflows[0].sha!==p.workflowBlob)return fail("wrong producer workflow blob");
 if(!Array.isArray(j.jobs)||j.total_count!==j.jobs.length||j.jobs.length!==1)return fail("unexpected or incomplete job inventory");
 const job=j.jobs[0];
 if(!id(job.id)||job.name!==p.job||job.run_id!==r.id||job.run_attempt!==1||job.head_sha!==r.head_sha||job.status!=="completed"||job.conclusion!=="success"||!Array.isArray(job.steps))return fail("producer job");
 for(const name of p.steps){
  const s=job.steps.filter(x=>x.name===name);
  if(s.length!==1||s[0].conclusion!=="success")return fail("required step");
 }
 if(!Array.isArray(ar.artifacts)||ar.total_count!==ar.artifacts.length||ar.artifacts.length!==1)return fail("unexpected or incomplete artifact inventory");
 const x=ar.artifacts[0],w=x.workflow_run;
 if(x.name!==p.artifact||!id(x.id)||x.expired!==false||!id(x.size_in_bytes)||x.size_in_bytes>p.maxBytes||!sha(x.digest)||!w||w.id!==r.id||w.repository_id!==p.repo||w.head_repository_id!==p.repo||w.head_branch!=="main"||w.head_sha!==r.head_sha)return fail("artifact binding");
 const started=time(job.started_at),ended=time(job.completed_at),created=time(x.created_at),updated=time(x.updated_at),expires=time(x.expires_at);
 if(![started,ended,created,updated,expires].every(Number.isFinite)||started>created||created>updated||updated>ended||ended>o.now||expires<=o.now||o.now-created>p.maxAgeMs)return fail("artifact freshness");
 return {state:"METADATA_ELIGIBLE_BYTES_UNVERIFIED",write:false,repo:p.repo,run:r.id,attempt:1,job:job.id,base:r.head_sha,artifact:x.id,artifactDigest:x.digest,size:x.size_in_bytes};
 } catch (_) {return {state:"REFUSED",reason:"malformed provider evidence",write:false};}
}
function fixture(){
 const base="a".repeat(40),blob="b".repeat(40),repo=1,workflow=2,run=3;
 const p={repo,workflow,workflowBlob:blob,path:".github/workflows/research.yml",job:"producer",steps:["generate","upload"],artifact:"candidate",events:["schedule","push","workflow_dispatch"],maxBytes:1024,maxAgeMs:3600000};
 const r={id:run,repository:{id:repo},head_repository:{id:repo},workflow_id:workflow,path:p.path,head_branch:"main",event:"schedule",head_sha:base,run_attempt:1,status:"completed",conclusion:"success"};
 return {p,o:{currentMain:base,requestedRun:run,now:Date.parse("2026-01-01T00:10:00Z"),run:r,attempt:{...r},tree:{commit:base,truncated:false,tree:[{path:p.path,type:"blob",mode:"100644",sha:blob}]},jobs:{total_count:1,jobs:[{id:4,name:p.job,run_id:run,run_attempt:1,head_sha:base,status:"completed",conclusion:"success",steps:[{name:"generate",conclusion:"success"},{name:"upload",conclusion:"success"}],started_at:"2026-01-01T00:00:00Z",completed_at:"2026-01-01T00:05:00Z"}]},artifacts:{total_count:1,artifacts:[{id:5,name:p.artifact,expired:false,size_in_bytes:20,digest:"sha256:"+"c".repeat(64),created_at:"2026-01-01T00:04:00Z",updated_at:"2026-01-01T00:04:00Z",expires_at:"2026-01-02T00:04:00Z",workflow_run:{id:run,repository_id:repo,head_repository_id:repo,head_branch:"main",head_sha:base}}]}}};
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
 test("malformed job",x=>x.jobs.jobs[0]=null);
 test("impossible date",x=>x.artifacts.artifacts[0].expires_at="2026-02-30T00:04:00Z");
 return n;
}
console.log(`${selftest()} synthetic metadata controls passed`);
export {inspectProvider,selftest};
