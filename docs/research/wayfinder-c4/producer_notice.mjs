// #22 consumer boundary: research-only; no workflow integration or authenticated acquisition.
function inspectNotice(context, notices) {
  // Decoded annotation messages from the expected step, not arbitrary logs.
  // Acquisition and authentication are separate. A producer claim never establishes delivery.
  const result=(state,reason,claim=null)=>({state,reason,claim,deliveryVerified:false,censusAccepted:false});
  const sha=x=>typeof x==="string"&&/^[0-9a-f]{40}$/.test(x);
  const id=x=>typeof x==="string"&&/^[1-9][0-9]{0,19}$/.test(x);
  if(!context||!["core","std"].includes(context.crate)||!id(context.run)||!id(context.attempt)||!sha(context.eventHead)||!["success","failure","cancelled","timed_out","skipped","neutral","action_required","stale","startup_failure"].includes(context.conclusion))return result("UNKNOWN","invalid context");
  if(context.conclusion!=="success")return result(["failure","timed_out"].includes(context.conclusion)?"FAILED":"UNKNOWN","step did not succeed");
  if(!Array.isArray(notices)||notices.length!==1||typeof notices[0]!=="string"||notices[0].length>2048)return result("UNKNOWN","missing or ambiguous notice");
  let n;
  try{n=JSON.parse(notices[0]);}catch{return result("UNKNOWN","invalid JSON");}
  if(!n||typeof n!=="object"||Array.isArray(n)||JSON.stringify(n)!==notices[0])return result("UNKNOWN","noncanonical or duplicate JSON fields");
  if(n.claim!=="producer"||n.run!==context.run||n.attempt!==context.attempt||!sha(n.head))return result("UNKNOWN","notice identity mismatch");
  const keys=Object.keys(n).sort().join("|");
  if(keys==="attempt|claim|crate|head|key|measured|outcome|run"){
    if(n.crate!==context.crate||n.measured!==context.eventHead||typeof n.key!=="string"||!/^[0-9a-f]{16}-[0-9a-f]{16}$/.test(n.key)||!["DEFERRED_DEADLINE","DEFERRED_STALE_KEY","FAILED"].includes(n.outcome))return result("UNKNOWN","invalid landing claim");
  }else if(keys==="attempt|base|claim|head|outcome|remote|run|subject"){
    if(n.subject!==`Regenerate the ${context.crate} register`||!sha(n.base)||!(n.remote===""||sha(n.remote))||!["NO_CHANGE","LANDED","REFUSED","DEFERRED_MOVED","DEFERRED_CONFLICT","DEFERRED_RETRY_LIMIT"].includes(n.outcome))return result("UNKNOWN","invalid push claim");
    if(n.outcome==="LANDED"&&n.remote!==n.head)return result("UNKNOWN","inconsistent landed claim");
    if(n.outcome==="NO_CHANGE"&&(n.base!==n.head||n.remote!==""))return result("UNKNOWN","inconsistent no-change claim");
  }else return result("UNKNOWN","unexpected schema");
  if(["FAILED","REFUSED"].includes(n.outcome))return result("FAILED","producer reported failure",n);
  if(n.outcome.startsWith("DEFERRED_"))return result("DEFERRED_CLAIM","not acceptance",n);
  return result("COMPLETION_CLAIM","independent remote, census and follow-up verification required",n);
}
function selftest(){
 const a="a".repeat(40),b="b".repeat(40),k="c".repeat(16)+"-"+"d".repeat(16);
 const c={crate:"core",run:"123",attempt:"1",eventHead:a,conclusion:"success"};
 const p={outcome:"LANDED",subject:"Regenerate the core register",base:a,head:b,remote:b,run:"123",attempt:"1",claim:"producer"};
 const l={outcome:"DEFERRED_STALE_KEY",crate:"core",measured:a,head:b,key:k,run:"123",attempt:"1",claim:"producer"};
 let count=0;
 function check(name,ctx,msgs,want){const got=inspectNotice(ctx,msgs);if(got.state!==want||got.deliveryVerified||got.censusAccepted)throw Error(name+": "+JSON.stringify(got));count++;}
 const q=x=>[JSON.stringify(x)];
 check("landed",c,q(p),"COMPLETION_CLAIM");
 check("no change",c,q({...p,outcome:"NO_CHANGE",head:a,remote:""}),"COMPLETION_CLAIM");
 for(const outcome of ["DEFERRED_MOVED","DEFERRED_CONFLICT","DEFERRED_RETRY_LIMIT"])check(outcome,c,q({...p,outcome}),"DEFERRED_CLAIM");
 for(const outcome of ["DEFERRED_DEADLINE","DEFERRED_STALE_KEY"])check(outcome,c,q({...l,outcome}),"DEFERRED_CLAIM");
 check("refused",c,q({...p,outcome:"REFUSED"}),"FAILED");
 check("failed claim",c,q({...l,outcome:"FAILED"}),"FAILED");
 for(const conclusion of ["failure","timed_out"])check(conclusion,{...c,conclusion},q(p),"FAILED");
 for(const conclusion of ["cancelled","skipped","neutral","action_required","stale","startup_failure"])check(conclusion,{...c,conclusion},q(p),"UNKNOWN");
 for(const patch of [{run:"124"},{attempt:"2"},{head:"HEAD"},{base:"HEAD"},{remote:a},{subject:"Regenerate the std register"},{claim:"verified"},{extra:true},{outcome:"SUCCESS"},{outcome:"NO_CHANGE"}])check("bad push "+JSON.stringify(patch),c,q({...p,...patch}),"UNKNOWN");
 for(const patch of [{crate:"std"},{measured:b},{key:"bad"},{key:"c".repeat(64)},{key:"c".repeat(32)},{outcome:"LANDED"}])check("bad land "+JSON.stringify(patch),c,q({...l,...patch}),"UNKNOWN");
 for(const msgs of [[],[JSON.stringify(p),JSON.stringify(p)],[JSON.stringify(p),JSON.stringify(l)],["null"],["[]"],["{"],[" "+JSON.stringify(p)],[JSON.stringify(p).replace('"claim":"producer"','"claim":"verified","claim":"producer"')],["x".repeat(2049)]])check("bad message "+String(msgs).slice(0,60),c,msgs,"UNKNOWN");
 check("std",{...c,crate:"std"},q({...p,subject:"Regenerate the std register"}),"COMPLETION_CLAIM");
 check("bad event head",{...c,eventHead:"main"},q(p),"UNKNOWN");
 check("bad run",{...c,run:"0"},q(p),"UNKNOWN");
 check("refreshed base is allowed",c,q({...p,base:"d".repeat(40)}),"COMPLETION_CLAIM");
 check("failure overrides ambiguous claims",{...c,conclusion:"failure"},q(p).concat(q(l)),"FAILED");
 return count;
}
console.log(`${selftest()} producer notice controls passed`);
export {inspectNotice,selftest};
