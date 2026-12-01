// Research-only pure model. No network, credentials or Git writes.
// Synthetic trusted observations are assumptions, NOT authenticated evidence.
// Run with node validator.mjs. No production integration or approval implied.
function decide(p,o,m,d,prior) {
 const no=reason=>({state:"REFUSED",reason,write:false});
 const h=(v,n)=>typeof v==="string"&&v.length===n&&/^[0-9a-f]+$/.test(v);
 const pos=v=>Number.isSafeInteger(v)&&v>0;
 const exact=(v,k)=>v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).sort().join("|")===k.slice().sort().join("|");
 const path=v=>typeof v==="string"&&v.length<=240&&/^[A-Za-z0-9_.\/-]+$/.test(v)&&v.split("/").every(x=>x&&x!=="."&&x!==".."&&x.toLowerCase()!==".git");
 const b=["repo","workflow","revision","event","ref","base","run","attempt","sdk","brand","artifact","artifactDigest","outputDigest","issued"];
 if(!exact(p,["id","repo","workflow","revision","sdk","maxAge","maxFiles","maxBytes","paths"])||typeof p.id!=="string"||! /^[A-Za-z0-9_.-]{1,128}$/.test(p.id)||![p.repo,p.workflow,p.maxAge,p.maxFiles,p.maxBytes].every(pos)||!h(p.revision,40)||!h(p.sdk,64)||!Array.isArray(p.paths)||!p.paths.length||!p.paths.every(path)||new Set(p.paths).size!==p.paths.length)return no("policy");
 if(!o||!exact(m,[...b,"files"])||!Array.isArray(d)||!Array.isArray(prior))return no("shape");
 if(b.some(k=>o[k]!==m[k]))return no("binding");
 if(![o.repo,o.workflow,o.run,o.attempt,o.artifact,o.issued,o.now].every(pos)||![o.revision,o.base,o.brand,o.main].every(v=>h(v,40))||![o.sdk,o.artifactDigest,o.outputDigest].every(v=>h(v,64)))return no("identity");
 if(o.repo!==p.repo||o.workflow!==p.workflow||o.revision!==p.revision||o.sdk!==p.sdk||o.ref!=="refs/heads/main"||!["schedule","push","workflow_dispatch"].includes(o.event)||!["provider","producer","artifactVerified","brandVerified","diffVerified","inventoryVerified"].every(k=>o[k]===true))return no("trust");
 if(o.issued>o.now||o.now-o.issued>p.maxAge)return no("freshness");
 if(!Array.isArray(m.files)||m.files.length!==d.length||d.length>p.maxFiles)return no("inventory");
 const fields=["path","old","next","oldMode","newMode","bytes"], rows=new Map(), seen=new Set(); let bytes=0;
 for(const r of m.files){if(!exact(r,fields)||!path(r.path)||rows.has(r.path))return no("manifest");rows.set(r.path,r)}
 for(const r of d){
  if(!exact(r,fields)||!path(r.path)||seen.has(r.path))return no("diff");seen.add(r.path);
  const x=rows.get(r.path);
  if(!x||fields.some(k=>x[k]!==r[k]))return no("mismatch");
  // Prototype permits only replacement of existing regular, non-executable files.
  if(!p.paths.includes(r.path)||r.oldMode!=="100644"||r.newMode!=="100644"||!h(r.old,64)||!h(r.next,64)||r.old===r.next||!Number.isSafeInteger(r.bytes)||r.bytes<0)return no("output policy");
  bytes+=r.bytes;if(!Number.isSafeInteger(bytes)||bytes>p.maxBytes)return no("size");
 }
 if(o.main!==o.base)return {state:"STALE_BASE",write:false};
 if(!d.length)return {state:"NO_CHANGE",write:false};
 const key=[p.id,o.repo,o.revision,o.base,o.sdk,o.brand,o.outputDigest].join(":");
 if(prior.length>1)return no("multiple candidates");
 if(prior.length===1){
  const c=prior[0];
  if(!c||c.verified!==true||c.repo!==o.repo||!h(c.head,40)||c.base!==o.base||c.state!=="OPEN")return no("candidate identity");
  if(c.key===key&&c.outputDigest===o.outputDigest)return {state:"ALREADY_OPEN",key,write:false};
  return {state:"CONFLICT",write:false};
 }
 // A plan only. Even this state cannot execute a write.
 return {state:"CANDIDATE_PLAN",key,write:false};
}
function reconcile(expected, observed){
 const fail=reason=>({state:"UNKNOWN",reason,write:false});
 if(!expected||!observed||observed.verified!==true||observed.repo!==expected.repo||observed.key!==expected.key)return fail("unverified readback");
 if(observed.state==="OPEN"&&observed.head===expected.head&&observed.base===expected.base&&observed.outputDigest===expected.outputDigest)return {state:"PR_OPENED",write:false};
 if(observed.state==="MERGED"&&observed.head===expected.head&&observed.outputDigest===expected.outputDigest&&observed.mergeTreeVerified===true&&observed.mainAncestryVerified===true&&observed.ownerApprovalVerified===true&&observed.mainGateVerified===true)return {state:"MERGED_VERIFIED",write:false};
 return fail("ambiguous or incomplete delivery");
}
function tests(){
 const A="a".repeat(40),B="b".repeat(40),C="c".repeat(40),D="d".repeat(64),E="e".repeat(64),F="f".repeat(64);
 const p={id:"synthetic-policy-v1",repo:1,workflow:2,revision:A,sdk:D,maxAge:100,maxFiles:2,maxBytes:100,paths:["CONFORMANCE.md","frontier.toml"]};
 const o={repo:1,workflow:2,revision:A,event:"schedule",ref:"refs/heads/main",base:B,run:3,attempt:1,sdk:D,brand:C,artifact:4,artifactDigest:E,outputDigest:F,issued:100,now:150,main:B,provider:true,producer:true,artifactVerified:true,brandVerified:true,diffVerified:true,inventoryVerified:true};
 const row={path:"CONFORMANCE.md",old:D,next:E,oldMode:"100644",newMode:"100644",bytes:10};
 const keys=["repo","workflow","revision","event","ref","base","run","attempt","sdk","brand","artifact","artifactDigest","outputDigest","issued"];
 const manifest=(obs,files)=>({...Object.fromEntries(keys.map(k=>[k,obs[k]])),files});
 const run=(obs=o,files=[row],claim=manifest(obs,files),prior=[])=>decide(p,obs,claim,files,prior);
 const checks=[];const test=(name,got,want)=>{if(got.state!==want||got.write!==false)throw Error(name+": "+JSON.stringify(got));checks.push(name)};
 const plan=run();test("valid plan",plan,"CANDIDATE_PLAN");test("empty diff",run(o,[]),"NO_CHANGE");
 for(const [k,v] of Object.entries({repo:9,workflow:9,revision:C,event:"pull_request",ref:"refs/heads/fork",sdk:E,provider:false,producer:false,artifactVerified:false,brandVerified:false,diffVerified:false,inventoryVerified:false,issued:1,now:99,attempt:0}))test("bad "+k,run({...o,[k]:v}),"REFUSED");
 test("stale",run({...o,main:C}),"STALE_BASE");
 test("forged attempt",run(o,[row],{...manifest(o,[row]),attempt:2}),"REFUSED");
 test("forged output digest",run(o,[row],{...manifest(o,[row]),outputDigest:D}),"REFUSED");
 for(const r of [{path:".github/workflows/core.yml"},{path:"crates/uorust/src/lib.rs"},{path:"README.md"},{path:"../frontier.toml"},{path:".git/config"},{oldMode:"120000"},{newMode:"100755"},{newMode:"160000"},{next:null},{old:null},{bytes:101},{next:D}])test("bad row "+JSON.stringify(r),run(o,[{...row,...r}]),"REFUSED");
 test("duplicate rows",run(o,[row,row]),"REFUSED");
 test("omitted row",run(o,[row],manifest(o,[])),"REFUSED");
 test("digest mismatch",run(o,[row],manifest(o,[{...row,next:F}])),"REFUSED");
 const candidate={verified:true,repo:1,head:C,base:B,state:"OPEN",key:plan.key,outputDigest:F};
 test("same candidate",run(o,[row],manifest(o,[row]),[candidate]),"ALREADY_OPEN");
 test("conflict",run(o,[row],manifest(o,[row]),[{...candidate,key:"different"}]),"CONFLICT");
 test("unverified candidate",run(o,[row],manifest(o,[row]),[{...candidate,verified:false}]),"REFUSED");
 test("multiple candidates",run(o,[row],manifest(o,[row]),[candidate,candidate]),"REFUSED");
 const expected={repo:1,key:plan.key,head:C,base:B,outputDigest:F};
 test("verified open",reconcile(expected,candidate),"PR_OPENED");
 test("ambiguous response",reconcile(expected,null),"UNKNOWN");
 test("wrong readback head",reconcile(expected,{...candidate,head:A}),"UNKNOWN");
 test("merge without approval",reconcile(expected,{...candidate,state:"MERGED",mergeTreeVerified:true,mainAncestryVerified:true,mainGateVerified:true}),"UNKNOWN");
 test("merge with full evidence",reconcile(expected,{...candidate,state:"MERGED",mergeTreeVerified:true,mainAncestryVerified:true,mainGateVerified:true,ownerApprovalVerified:true}),"MERGED_VERIFIED");
 for(const patch of [{maxAge:undefined},{maxFiles:undefined},{maxBytes:undefined},{maxAge:0},{maxFiles:1.5},{maxBytes:NaN},{paths:"CONFORMANCE.md,frontier.toml"},{paths:["../bad"]},{paths:["frontier.toml","frontier.toml"]},{extra:true}]){
  test("bad policy "+JSON.stringify(patch),decide({...p,...patch},o,manifest(o,[row]),[row],[]),"REFUSED");
 }
 const stale={...o,main:C};const forged={...row,path:"../../.git/config",oldMode:"120000",bytes:-1};
 test("malformed stale manifest",run(stale,[forged]),"REFUSED");
 test("stale omitted row",run(stale,[row],manifest(stale,[])),"REFUSED");
 return checks;
}
const passed=tests(); console.log(`${passed.length} synthetic tests passed`); for(const name of passed) console.log('PASS '+name);
export {decide,reconcile,tests};
