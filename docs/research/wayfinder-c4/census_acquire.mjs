// #22 native read-only metadata collector. No log-derived acceptance or publication authority.
import {execFileSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
function acquireCensus(get, policy, runId, attempt) {
  const refuse=reason=>({state:"UNKNOWN",reason,write:false,censusAccepted:false,deliveryVerified:false});
  const id=x=>Number.isSafeInteger(x)&&x>0;
  const sha=x=>typeof x==="string"&&/^[0-9a-f]{40}$/.test(x);
  const states=["success","failure","cancelled","timed_out","skipped","neutral","action_required","stale","startup_failure"];
  const repo="UOR-Foundation/UORust",repoId=1454313193;
  if(typeof get!=="function"||!policy||!["core","std"].includes(policy.crate)||!id(runId)||!id(attempt)||!sha(policy.workflowBlob))return refuse("invalid inputs");
  const workflow=policy.crate==="core"?416740776:416814443;
  const workflowPath=`.github/workflows/${policy.crate}.yml`;
  const root=`repos/${repo}/actions/runs/${runId}`;
  const match=x=>x&&x.id===runId&&x.run_attempt===attempt&&x.repository?.id===repoId&&x.head_repository?.id===repoId&&x.workflow_id===workflow&&x.path===workflowPath&&x.head_branch==="main"&&["push","schedule","workflow_dispatch"].includes(x.event)&&sha(x.head_sha)&&x.status==="completed"&&states.includes(x.conclusion);
  try {
    const current=get(root), historical=get(`${root}/attempts/${attempt}`);
    if(!match(current)||!match(historical)||current.head_sha!==historical.head_sha||current.event!==historical.event||current.conclusion!==historical.conclusion)return refuse("run or attempt identity");
    const head=current.head_sha;
    const workflowFile=get(`repos/${repo}/contents/${workflowPath}?ref=${head}`);
    if(!workflowFile||workflowFile.type!=="file"||workflowFile.path!==workflowPath||workflowFile.sha!==policy.workflowBlob)return refuse("workflow blob mismatch");
    const jobs=[],seen=new Set(); let total;
    for(let page=1;page<=10;page++){
      const x=get(`${root}/attempts/${attempt}/jobs?per_page=100&page=${page}`);
      if(!x||!Number.isSafeInteger(x.total_count)||x.total_count<1||x.total_count>1000||!Array.isArray(x.jobs)||x.jobs.length>100||x.jobs.length===0)return refuse("invalid or incomplete job inventory");
      if(total===undefined)total=x.total_count;
      if(total!==x.total_count)return refuse("job inventory changed");
      for(const j of x.jobs){
        if(!j||!id(j.id)||seen.has(j.id)||j.run_id!==runId||j.run_attempt!==attempt||j.head_sha!==head||j.status!=="completed"||!states.includes(j.conclusion))return refuse("job identity, duplication or nonterminal state");
        seen.add(j.id);jobs.push(j);
      }
      if(jobs.length===total)break;
      if(jobs.length>total||x.jobs.length!==100)return refuse("incomplete page");
    }
    if(jobs.length!==total)return refuse("job inventory incomplete");
    const merges=jobs.filter(j=>j.name===`merge the ${policy.crate} register and push it`);
    if(merges.length!==1)return refuse("missing or ambiguous merge job");
    const j=merges[0];
    const again=get(root);
    if(!match(again)||again.head_sha!==head||again.event!==current.event||again.conclusion!==current.conclusion)return refuse("run changed during acquisition");
    if(j.conclusion==="skipped")return {...refuse("merge job skipped"),state:"NO_DELIVERY_ATTEMPT_ESTABLISHED",job:j.id,run:runId,attempt};
    if(!Array.isArray(j.steps))return refuse("missing step inventory");
    const stepIds=new Set();
    for(const s of j.steps){
      if(!s||!id(s.number)||stepIds.has(s.number)||typeof s.name!=="string"||s.status!=="completed"||!states.includes(s.conclusion))return refuse("invalid terminal step inventory");
      stepIds.add(s.number);
    }
    const targets=j.steps.filter(s=>s.name==="Push the merged register and regenerate the model from it");
    if(targets.length!==1)return refuse("missing or ambiguous delivery step");
    const step=targets[0];
    const conclusion=step.conclusion==="success"?(j.conclusion==="success"?current.conclusion:j.conclusion):step.conclusion;
    const context={repo:repoId,workflow,job:j.id,step:step.number,crate:policy.crate,run:String(runId),attempt:String(attempt),eventHead:head,conclusion};
    return {state:["failure","timed_out"].includes(conclusion)?"FAILED":conclusion==="success"?"TERMINAL_METADATA_ONLY":"UNKNOWN",reason:"no step-scoped authenticated notice or independent delivery proof acquired",context,workflowBlob:policy.workflowBlob,jobCount:total,write:false,censusAccepted:false,deliveryVerified:false};
  }catch{return refuse("provider acquisition failed");}
}
function selftest(){
 const head="a".repeat(40),blob="b".repeat(40),p={crate:"core",workflowBlob:blob},run=123,attempt=1,root=`repos/UOR-Foundation/UORust/actions/runs/${run}`;
 const meta={id:run,run_attempt:attempt,repository:{id:1454313193},head_repository:{id:1454313193},workflow_id:416740776,path:".github/workflows/core.yml",head_branch:"main",event:"schedule",head_sha:head,status:"completed",conclusion:"success"};
 const step={number:12,name:"Push the merged register and regenerate the model from it",status:"completed",conclusion:"success"};
 const generic=i=>({id:i+1000,name:`translate ${i}`,run_id:run,run_attempt:attempt,head_sha:head,status:"completed",conclusion:"success",steps:[]});
 const merge={...generic(100),name:"merge the core register and push it",steps:[step]};
 const all=Array.from({length:100},(_,i)=>generic(i)).concat(merge);
 const clone=x=>JSON.parse(JSON.stringify(x));
 function fixture(){return {[root]:clone(meta),[`${root}/attempts/1`]:clone(meta),[`repos/UOR-Foundation/UORust/contents/.github/workflows/core.yml?ref=${head}`]:{type:"file",path:meta.path,sha:blob},[`${root}/attempts/1/jobs?per_page=100&page=1`]:{total_count:101,jobs:clone(all.slice(0,100))},[`${root}/attempts/1/jobs?per_page=100&page=2`]:{total_count:101,jobs:[clone(merge)]}};}
 let n=0;
 function test(name,change,want,reason){const f=fixture();change(f);const got=acquireCensus(k=>{if(!(k in f))throw Error("missing endpoint");return f[k]},p,run,attempt);if(got.state!==want||got.write||got.censusAccepted||got.deliveryVerified||(reason&&got.reason!==reason))throw Error(name+JSON.stringify(got));n++;}
 const first=`${root}/attempts/1/jobs?per_page=100&page=1`,second=`${root}/attempts/1/jobs?per_page=100&page=2`,file=`repos/UOR-Foundation/UORust/contents/.github/workflows/core.yml?ref=${head}`;
 test("merge beyond page one",()=>{},"TERMINAL_METADATA_ONLY");
 test("truncated connector page",f=>f[first].jobs=f[first].jobs.slice(0,30),"UNKNOWN","incomplete page");
 test("duplicate job",f=>f[second].jobs[0].id=f[first].jobs[0].id,"UNKNOWN");
 test("changed total",f=>f[second].total_count=102,"UNKNOWN");
 test("missing page",f=>delete f[second],"UNKNOWN");
 test("stale attempt",f=>f[root].run_attempt=2,"UNKNOWN");
 test("wrong workflow",f=>f[root].workflow_id=416814443,"UNKNOWN");
 test("wrong blob",f=>f[file].sha=head,"UNKNOWN");
 test("job from another run",f=>f[second].jobs[0].run_id=99,"UNKNOWN");
 test("job from another attempt",f=>f[second].jobs[0].run_attempt=2,"UNKNOWN");
 test("job from another head",f=>f[second].jobs[0].head_sha=blob,"UNKNOWN");
 test("failed step",f=>f[second].jobs[0].steps[0].conclusion="failure","FAILED");
 test("job failure overrides green step",f=>f[second].jobs[0].conclusion="failure","FAILED");
 test("run failure overrides green job",f=>{f[root].conclusion="failure";f[`${root}/attempts/1`].conclusion="failure"},"FAILED");
 test("idle skipped merge",f=>f[second].jobs[0].conclusion="skipped","NO_DELIVERY_ATTEMPT_ESTABLISHED");
 test("missing merge",f=>f[second].jobs[0].name="other","UNKNOWN");
 test("duplicate step",f=>f[second].jobs[0].steps.push({...step}),"UNKNOWN");
 test("step skipped",f=>f[second].jobs[0].steps[0].conclusion="skipped","UNKNOWN");
 {const f=fixture();let reads=0;const x=acquireCensus(k=>k===root&&++reads===2?{...meta,run_attempt:2}:f[k],p,run,attempt);if(x.reason!=="run changed during acquisition")throw Error("rerun race");n++;}
 return n;
}
// Only fixed, internally generated GET endpoints are passed to gh. Authentication remains in the host's gh configuration.
function ghGet(endpoint){return JSON.parse(execFileSync('gh',['api','--hostname','github.com','--method','GET',endpoint],{encoding:'utf8',timeout:45000,maxBuffer:8*1024*1024,stdio:['ignore','pipe','pipe']}));}
if(process.argv[1]&&fileURLToPath(import.meta.url)===process.argv[1]){
 const [crate,workflowBlob,run,attempt]=process.argv.slice(2);
 if(crate==='--selftest')console.log(selftest()+' acquisition controls passed');
 else if(process.argv.length!==6||!/^\d+$/.test(run||'')||!/^\d+$/.test(attempt||'')){console.error('usage: node census_acquire.mjs <core|std> <approved-workflow-blob> <run> <attempt>');process.exitCode=2;}
 else {const result=acquireCensus(ghGet,{crate,workflowBlob},Number(run),Number(attempt));console.log(JSON.stringify(result,null,2));process.exitCode=result.state==='TERMINAL_METADATA_ONLY'?0:1;}
}
export {acquireCensus,selftest};
