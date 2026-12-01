// Research-only typed census outcomes for #22. No network, I/O, credentials or production authority.
// All observed verification flags must eventually come from independently authenticated adapters; fixtures are synthetic.
function classify(policy, observed) {
  const unknown = reason => ({outcome:"UNKNOWN",reason,censusAccepted:false,deliveryVerified:false,followupRequired:true});
  const bad = reason => ({outcome:"FAILED",reason,censusAccepted:false,deliveryVerified:false,followupRequired:true});
  const oid = x=>typeof x==="string"&&/^[0-9a-f]{40}$/.test(x);
  const digest=x=>typeof x==="string"&&/^[0-9a-f]{64}$/.test(x);
  const positive=x=>Number.isSafeInteger(x)&&x>0;
  if(!policy||typeof policy!=="object"||Array.isArray(policy)||Object.keys(policy).sort().join("|")!=="crates|maxAttempts|repo|workflow"||![policy.repo,policy.workflow,policy.maxAttempts].every(positive)||!Array.isArray(policy.crates)||!policy.crates.length||!policy.crates.every(x=>typeof x==="string"&&/^[A-Za-z0-9_-]{1,128}$/.test(x))||new Set(policy.crates).size!==policy.crates.length)return unknown("invalid policy");
  if(!observed||observed.metadataVerified!==true||observed.repo!==policy.repo||observed.workflow!==policy.workflow||!policy.crates.includes(observed.crate)||!positive(observed.run)||!positive(observed.attempt)||!oid(observed.measured)||!oid(observed.base)||!digest(observed.measuredKey)||!digest(observed.baseKey))return unknown("invalid or unverified producer identity");
  if(!Number.isSafeInteger(observed.sdkExit)||observed.sdkExit<0||observed.sdkExit>255)return unknown("missing SDK disposition");
  if(observed.sdkExit!==0)return bad("SDK failed: "+observed.sdkExit);
  const receipt=(outcome,reason,censusAccepted=false,deliveryVerified=false,followupRequired=true)=>({outcome,reason,censusAccepted,deliveryVerified,followupRequired,identity:{repo:observed.repo,workflow:observed.workflow,crate:observed.crate,run:observed.run,attempt:observed.attempt,measured:observed.measured,base:observed.base,measuredKey:observed.measuredKey,baseKey:observed.baseKey}});
  if(observed.stop==="STALE_KEY"){
    if(observed.measuredKey===observed.baseKey||observed.remoteVerified!==true||!oid(observed.remote)||observed.remote!==observed.base||observed.deliveryAttempted!==false)return unknown("stale-key evidence missing");
    return receipt("DEFERRED_STALE_KEY","MIR key changed");
  }
  if(observed.stop==="DEADLINE"){
    if(!positive(observed.deadline)||!positive(observed.now)||!Number.isSafeInteger(observed.nextCost)||observed.nextCost<0||!Number.isSafeInteger(observed.now+observed.nextCost)||observed.now+observed.nextCost<=observed.deadline||observed.deliveryAttempted!==false)return unknown("deadline evidence missing");
    return receipt("DEFERRED_DEADLINE","next attempt exceeds deadline");
  }
  if(observed.stop==="CONFLICT"){
    if(observed.conflictVerified!==true||observed.remoteVerified!==true||!oid(observed.remote)||observed.remote===observed.base||observed.deliveryAttempted!==false)return unknown("conflict evidence missing");
    return receipt("DEFERRED_CONFLICT","verified conflict with changed main");
  }
  if(observed.stop==="RETRY_LIMIT"){
    if(!positive(policy.maxAttempts)||observed.attempts!==policy.maxAttempts||observed.remoteVerified!==true||!oid(observed.remote)||observed.remote===observed.base||observed.raceVerified!==true)return unknown("retry exhaustion evidence missing");
    return receipt("DEFERRED_RETRY_LIMIT","verified retry exhaustion");
  }
  if(observed.stop==="REFUSED")return bad("delivery refused");
  if(observed.stop!=="COMPLETE")return unknown("unrecognized disposition");
  if(observed.measuredKey!==observed.baseKey||observed.censusVerified!==true||observed.remoteVerified!==true||!oid(observed.remote)||!digest(observed.outputDigest)||!digest(observed.remoteDigest)||observed.outputDigest!==observed.remoteDigest)return unknown("current census or output unverified");
  if(observed.delivery==="NO_CHANGE"){
    if(observed.remote!==observed.base||observed.deliveryAttempted!==false||observed.diffEmpty!==true)return unknown("no-op not established");
    return receipt("NO_CHANGE_VERIFIED","verified current output already present",true,true,false);
  }
  if(observed.delivery==="LANDED"){
    if(!oid(observed.candidate)||observed.candidate===observed.base||observed.candidate!==observed.remote||observed.deliveryAttempted!==true||observed.lineageVerified!==true)return unknown("candidate not verified on main");
    if(observed.dispatchVerified!==true)return receipt("LANDED_FOLLOWUP_UNVERIFIED","output landed; downstream dispatch not established",true,true,true);
    return receipt("LANDED_VERIFIED","exact candidate and followup verified",true,true,false);
  }
  return unknown("delivery result not established");
}
function selftest(){
 const a="a".repeat(40),b="b".repeat(40),d="d".repeat(64),e="e".repeat(64);
 const p={repo:1,workflow:2,crates:["core","std"],maxAttempts:5};
 const o={repo:1,workflow:2,crate:"core",run:3,attempt:1,measured:a,base:a,measuredKey:d,baseKey:d,metadataVerified:true,sdkExit:0,stop:"COMPLETE",delivery:"LANDED",candidate:b,remote:b,remoteVerified:true,censusVerified:true,outputDigest:e,remoteDigest:e,lineageVerified:true,deliveryAttempted:true,dispatchVerified:true};
 let n=0;
 function test(name,patch,want,accept=false,delivered=false,followup=true){const r=classify(p,{...o,...patch});if(r.outcome!==want||r.censusAccepted!==accept||r.deliveryVerified!==delivered||r.followupRequired!==followup)throw Error(name+JSON.stringify(r));n++;}
 test("land",{},"LANDED_VERIFIED",true,true,false);
 test("dispatch uncertain",{dispatchVerified:false},"LANDED_FOLLOWUP_UNVERIFIED",true,true,true);
 test("sdk failure",{sdkExit:42},"FAILED");
 test("refusal",{stop:"REFUSED"},"FAILED");
 test("no change",{delivery:"NO_CHANGE",remote:a,deliveryAttempted:false,diffEmpty:true},"NO_CHANGE_VERIFIED",true,true,false);
 test("false no change",{delivery:"NO_CHANGE",remote:a,deliveryAttempted:false,diffEmpty:false},"UNKNOWN");
 test("stale",{stop:"STALE_KEY",baseKey:e,remote:a,deliveryAttempted:false},"DEFERRED_STALE_KEY");
 test("false stale",{stop:"STALE_KEY",remote:a,deliveryAttempted:false},"UNKNOWN");
 test("deadline",{stop:"DEADLINE",deadline:100,now:90,nextCost:11,deliveryAttempted:false},"DEFERRED_DEADLINE");
 test("not exhausted",{stop:"DEADLINE",deadline:100,now:90,nextCost:10,deliveryAttempted:false},"UNKNOWN");
 test("conflict",{stop:"CONFLICT",conflictVerified:true,deliveryAttempted:false},"DEFERRED_CONFLICT");
 test("fake conflict",{stop:"CONFLICT",conflictVerified:false,deliveryAttempted:false},"UNKNOWN");
 test("retry",{stop:"RETRY_LIMIT",attempts:5,raceVerified:true},"DEFERRED_RETRY_LIMIT");
 test("premature retry",{stop:"RETRY_LIMIT",attempts:4,raceVerified:true},"UNKNOWN");
 for(const [k,v] of Object.entries({repo:9,workflow:9,crate:"wrong",run:0,attempt:0,metadataVerified:false,measured:"HEAD",base:"HEAD",measuredKey:"fake",baseKey:e,sdkExit:undefined,remoteVerified:false,remote:a,censusVerified:false,remoteDigest:d,lineageVerified:false,deliveryAttempted:false,stop:"other",delivery:"other"}))test("bad "+k,{[k]:v},"UNKNOWN");
 for(const patch of [{crates:"core,std"},{crates:[]},{crates:["core","core"]},{crates:[null]},{maxAttempts:undefined},{maxAttempts:0},{repo:NaN},{extra:true}]){
  const r=classify({...p,...patch},o);if(r.outcome!=="UNKNOWN"||r.censusAccepted||r.deliveryVerified||!r.followupRequired)throw Error("bad policy "+JSON.stringify(patch));n++;
 }
 const partial=classify({...p,crates:"core,std"},{...o,crate:"cor"});if(partial.outcome!=="UNKNOWN"||partial.censusAccepted)throw Error("substring policy");n++;
 return n;
}
console.log(`${selftest()} synthetic receipt controls passed`);
export {classify,selftest};
