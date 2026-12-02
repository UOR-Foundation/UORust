// #22 research-only join. No publication, workflow integration or authentication.
import {inspectNotice} from './producer_notice.mjs';
import {classify} from './census_receipt.mjs';
function joinCensus(policy, context, notices, evidence) {
  // Research only. Evidence must originate in a separate authenticated acquisition
  // path. This function binds observations; it does not authenticate that path.
  const stop=(outcome,reason)=>({outcome,reason,censusAccepted:false,deliveryVerified:false,followupRequired:true,write:false});
  try {
    const n=inspectNotice(context,notices);
    if(n.state==="FAILED")return stop("FAILED",n.reason);
    if(n.state==="UNKNOWN")return stop("UNKNOWN",n.reason);
    if(n.state==="DEFERRED_CLAIM")return stop("DEFERRED_UNVERIFIED",n.claim.outcome);
    if(n.state!=="COMPLETION_CLAIM")return stop("UNKNOWN","unexpected notice state");
    const c=n.claim;
    const id=x=>Number.isSafeInteger(x)&&x>0;
    if(!policy||!evidence||!id(context.repo)||!id(context.workflow)||!id(context.job)||!id(context.step)||context.repo!==policy.repo||context.workflow!==policy.workflow||
       evidence.repo!==context.repo||evidence.workflow!==context.workflow||evidence.job!==context.job||evidence.step!==context.step||
       !id(evidence.run)||!id(evidence.attempt)||String(evidence.run)!==context.run||String(evidence.attempt)!==context.attempt||
       evidence.crate!==context.crate||evidence.measured!==context.eventHead||evidence.base!==c.base||
       evidence.metadataVerified!==true||evidence.stop!=="COMPLETE"||evidence.delivery!==c.outcome)
      return stop("UNKNOWN","independent observation identity mismatch");
    if(c.outcome==="LANDED"){
      if(evidence.candidate!==c.head||evidence.remote!==c.remote)return stop("UNKNOWN","candidate or remote mismatch");
    }else if(c.outcome==="NO_CHANGE"){
      if(evidence.candidate!==c.base||evidence.remote!==c.base)return stop("UNKNOWN","no-change tree mismatch");
    }else return stop("UNKNOWN","unexpected completion claim");
    const v=classify(policy,evidence);
    return {...v,write:false,scope:"RESEARCH_JOIN_ONLY"};
  }catch{return stop("UNKNOWN","malformed joined evidence");}
}
function selftest(){
 const a="a".repeat(40),b="b".repeat(40),c="c".repeat(40),d="d".repeat(64),e="e".repeat(64);
 const p={repo:1,workflow:2,crates:["core","std"],maxAttempts:5};
 const ctx={repo:1,workflow:2,job:4,step:12,crate:"core",run:"3",attempt:"1",eventHead:a,conclusion:"success"};
 const n={outcome:"LANDED",subject:"Regenerate the core register",base:a,head:b,remote:b,run:"3",attempt:"1",claim:"producer"};
 const o={repo:1,workflow:2,job:4,step:12,crate:"core",run:3,attempt:1,measured:a,base:a,measuredKey:d,baseKey:d,metadataVerified:true,sdkExit:0,stop:"COMPLETE",delivery:"LANDED",candidate:b,remote:b,remoteVerified:true,censusVerified:true,outputDigest:e,remoteDigest:e,lineageVerified:true,deliveryAttempted:true,dispatchVerified:true};
 let count=0;
 function check(name,context,notices,evidence,want,accept=false,delivery=false,followup=true,policy=p){
   const x=joinCensus(policy,context,notices,evidence);
   if(x.outcome!==want||x.censusAccepted!==accept||x.deliveryVerified!==delivery||x.followupRequired!==followup||x.write!==false)throw Error(name+" "+JSON.stringify(x));count++;
 }
 const q=x=>[JSON.stringify(x)];
 check("joined land",ctx,q(n),o,"LANDED_VERIFIED",true,true,false);
 check("followup missing",ctx,q(n),{...o,dispatchVerified:false},"LANDED_FOLLOWUP_UNVERIFIED",true,true,true);
 check("valid refreshed base",ctx,q({...n,base:c}),{...o,base:c},"LANDED_VERIFIED",true,true,false);
 const noop={...n,outcome:"NO_CHANGE",head:a,remote:""};
 const ne={...o,delivery:"NO_CHANGE",candidate:a,remote:a,diffEmpty:true,deliveryAttempted:false};
 check("no change",ctx,q(noop),ne,"NO_CHANGE_VERIFIED",true,true,false);
 check("no change wrong candidate",ctx,q(noop),{...ne,candidate:b},"UNKNOWN");
 check("no change wrong digest",ctx,q(noop),{...ne,remoteDigest:d},"UNKNOWN");
 check("no change no empty diff",ctx,q(noop),{...ne,diffEmpty:false},"UNKNOWN");
 check("failure overrides land", {...ctx,conclusion:"failure"},q(n),o,"FAILED");
 check("cancelled", {...ctx,conclusion:"cancelled"},q(n),o,"UNKNOWN");
 check("missing",ctx,[],o,"UNKNOWN");
 check("duplicate",ctx,q(n).concat(q(n)),o,"UNKNOWN");
 check("producer only",ctx,q(n),null,"UNKNOWN");
 check("coherent substitution of candidate and remote",ctx,q(n),{...o,candidate:c,remote:c},"UNKNOWN");
 check("missing step", {...ctx,step:undefined},q(n),o,"UNKNOWN");
 check("producer refusal",ctx,q({...n,outcome:"REFUSED"}),o,"FAILED");
 for(const outcome of ["DEFERRED_MOVED","DEFERRED_CONFLICT","DEFERRED_RETRY_LIMIT"])check(outcome,ctx,q({...n,outcome}),o,"DEFERRED_UNVERIFIED");
 for(const outcome of ["DEFERRED_DEADLINE","DEFERRED_STALE_KEY"])check(outcome,ctx,q({outcome,crate:"core",measured:a,head:b,key:"a".repeat(16)+"-"+"b".repeat(16),run:"3",attempt:"1",claim:"producer"}),o,"DEFERRED_UNVERIFIED");
 for(const patch of [{repo:9},{workflow:9},{job:5},{step:13},{crate:"std"},{run:9},{attempt:2},{measured:c},{base:c},{candidate:c},{remote:c},{stop:"STALE_KEY"},{delivery:"NO_CHANGE"},{metadataVerified:false},{censusVerified:false},{remoteVerified:false},{lineageVerified:false},{deliveryAttempted:false},{baseKey:e},{remoteDigest:d}])check("evidence mismatch "+JSON.stringify(patch),ctx,q(n),{...o,...patch},"UNKNOWN");
 check("sdk failure",ctx,q(n),{...o,sdkExit:42},"FAILED");
 for(const patch of [{repo:9},{workflow:9},{job:5},{step:13},{eventHead:c},{run:"4"},{attempt:"2"}])check("context mismatch "+JSON.stringify(patch),{...ctx,...patch},q(n),o,"UNKNOWN");
 check("policy repo mismatch",ctx,q(n),o,"UNKNOWN",false,false,true,{...p,repo:9});
 check("policy crate mismatch",ctx,q(n),o,"UNKNOWN",false,false,true,{...p,crates:["std"]});
 return count;
}
console.log(`${selftest()} joined census controls passed`);
export {joinCensus,selftest};
