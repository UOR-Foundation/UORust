// Research-only pure model. No network, credentials or Git writes.
// Synthetic trusted observations are assumptions, NOT authenticated evidence.
// Run with node validator.mjs. No production integration or approval implied.
import {fileURLToPath} from 'node:url';
// Immutable generate-route output allowlist: exact file paths, never roots or patterns. Pinned from UORust main
// ebfb8d94ffa3aff4d3ec25e93ca99a9d7570020c: the producer contract is .github/workflows/generate.yml (blob 6b9534a4)
// WRITTEN="CONFORMANCE.md README.md app model brand crates xtask frontier.toml lift-verdicts.toml"; narrowed to the
// files that scripts/ci/merge-main.sh (blob 581c62db) lists as written WHOLE by a `just generate` writer, each a
// regular 100644 blob at that commit. Deliberately excluded (narrower than the contract): app/lexlean.lock and every
// other lock (template.lock, prismpm.lock, brand/*.lock), the thermostat-prism/ directory entry, README.md, brand/,
// model/, xtask/, rustfmt-touched sources, partially rewritten facets, and all of .github/. Policy may narrow, never expand.
const GENERATE_OUTPUTS=Object.freeze(["frontier.toml","lift-verdicts.toml","CONFORMANCE.md",
 "crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml","app/src/Architecture.lex.tex","app/src/Design.lex.tex",
 "app/src/Features.lex.tex","app/src/Security.lex.tex","app/src/Quality.lex.tex","app/src/Release.lex.tex",
 "app/src/Cadence.lex.tex","app/src/Brand.lex.tex","app/src/Users.lex.tex","app/src/Foundation/Experience/V1/Model.lex.tex"]);
// Finite hard ceilings (maxAge in seconds). Adapters: artifact_bytes MAX_FILES/MAX_TOTAL, tree_evidence MAX_CHANGES/MAX_TOTAL.
const CEILINGS=Object.freeze({maxAge:86400,maxFiles:100,maxBytes:16*1024*1024});
function decide(p,o,m,d,prior) {
 const no=reason=>({state:"REFUSED",reason,write:false});
 const h=(v,n)=>typeof v==="string"&&v.length===n&&/^[0-9a-f]+$/.test(v);
 const pos=v=>Number.isSafeInteger(v)&&v>0;
 const exact=(v,k)=>v&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).sort().join("|")===k.slice().sort().join("|");
 const path=v=>typeof v==="string"&&v.length<=240&&/^[A-Za-z0-9_.\/-]+$/.test(v)&&v.split("/").every(x=>x&&x!=="."&&x!==".."&&x.toLowerCase()!==".git");
 const b=["repo","workflow","revision","event","ref","base","run","attempt","sdk","brand","artifact","artifactDigest","outputDigest","issued"];
 if(!exact(p,["id","repo","workflow","revision","sdk","maxAge","maxFiles","maxBytes","paths"])||typeof p.id!=="string"||! /^[A-Za-z0-9_.-]{1,128}$/.test(p.id)||![p.repo,p.workflow,p.maxAge,p.maxFiles,p.maxBytes].every(pos)||!h(p.revision,40)||!h(p.sdk,64)||!Array.isArray(p.paths)||!p.paths.length||!p.paths.every(path)||new Set(p.paths).size!==p.paths.length||!p.paths.every(x=>GENERATE_OUTPUTS.includes(x))||p.maxAge>CEILINGS.maxAge||p.maxFiles>CEILINGS.maxFiles||p.maxBytes>CEILINGS.maxBytes)return no("policy");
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
 // --- A3 controls (added) ---
 const pol=(patch,rows=[row],obs=o)=>decide({...p,...patch},obs,manifest(obs,rows),rows,[]);
 const old={...o,issued:1,now:1e15};
 test("policy maxAge MAX_SAFE_INTEGER with ancient evidence",pol({maxAge:Number.MAX_SAFE_INTEGER},[row],old),"REFUSED");
 test("policy maxAge above ceiling",pol({maxAge:CEILINGS.maxAge+1}),"REFUSED");
 test("policy maxFiles above ceiling",pol({maxFiles:CEILINGS.maxFiles+1}),"REFUSED");
 test("policy maxBytes above ceiling",pol({maxBytes:CEILINGS.maxBytes+1}),"REFUSED");
 test("policy at hard ceilings",pol({maxAge:CEILINGS.maxAge,maxFiles:CEILINGS.maxFiles,maxBytes:CEILINGS.maxBytes}),"CANDIDATE_PLAN");
 test("policy equal to full allowlist",pol({paths:[...GENERATE_OUTPUTS]}),"CANDIDATE_PLAN");
 const at=x=>({...row,path:x});
 for(const x of [".github/workflows/core.yml",".github/workflows/generate.yml","template.lock","prismpm.lock","app/lexlean.lock","brand/foundation.lock","Cargo.lock","README.md","crates/uorust/src/lib.rs","xtask/src/main.rs","app/src/System.lex.tex","crates/uorust/tests/fixtures/thermostat-prism/frontier.toml","model/routes.toml"])
  test("substitution outside allowlist "+x,pol({paths:[x]},[at(x)]),"REFUSED");
 for(const x of ["Frontier.toml","FRONTIER.TOML","conformance.md","./frontier.toml","frontier.toml/","//frontier.toml","app//src/Brand.lex.tex","app\\src\\Brand.lex.tex","frontier.toml\\","frontier.t\u043eml","frontier.toml\u200b","\uff46rontier.toml","frontier.toml ","crates/uorust/tests/fixtures/mir-path/../../../../../frontier.toml"]){
  test("alias policy "+JSON.stringify(x),pol({paths:[x]},[at(x)]),"REFUSED");
  test("alias row "+JSON.stringify(x),run(o,[at(x)]),"REFUSED");
 }
 let frozen=false;try{GENERATE_OUTPUTS.push(".github/workflows/core.yml")}catch(_){frozen=true}
 test("allowlist is immutable",frozen&&!GENERATE_OUTPUTS.includes(".github/workflows/core.yml")?{state:"REFUSED",write:false}:{state:"MUTATED",write:false},"REFUSED");
 return checks;
}
if(process.argv[1]&&fileURLToPath(import.meta.url)===process.argv[1]){const passed=tests(); console.log(`${passed.length} synthetic tests passed`); for(const name of passed) console.log('PASS '+name);}
export {decide,reconcile,tests,GENERATE_OUTPUTS,CEILINGS};
