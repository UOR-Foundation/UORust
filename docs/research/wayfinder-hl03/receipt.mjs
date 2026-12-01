// HL-03 research-only receipt inventory reconciliation; no network, credentials, worker, publisher or writes.
// Expected inventory must be independently discovered from the exact build and native test listing.
// Digests are compared identifiers only, not recomputed here. Authentication, replay protection across
// requests, complete Cargo/doctest discovery, output verification and execution remain unimplemented.
// Times are integer epoch seconds. The 24h bound and size limits are provisional research constraints.
// Run: node receipt.mjs. A matched observation is NEVER a native acceptance result.
function reconcile(expected, receipt) {
  const fail = reason => ({state:"REFUSED",reason,write:false});
  const exact = (v, keys) => v !== null && typeof v === "object" && !Array.isArray(v) && Object.keys(v).length===keys.length && keys.every(k=>Object.hasOwn(v,k));
  const oid = v=>typeof v==="string"&&/^[0-9a-f]{40}$/.test(v);
  const sha = v=>typeof v==="string"&&/^[0-9a-f]{64}$/.test(v);
  const name = v=>typeof v==="string"&&v.length>0&&v.length<=512&&!/[\u0000-\u001f\u007f]/.test(v);
  const pos=v=>Number.isSafeInteger(v)&&v>0;
  const keys=["tree","toolchainDigest","environmentDigest","invocationDigest","host","nonce","attempt","issued","expires","harnesses"];
  const bind=keys.slice(0,-1);
  const identity = v=>oid(v.tree)&&[v.toolchainDigest,v.environmentDigest,v.invocationDigest,v.nonce].every(sha)&&name(v.host)&&pos(v.attempt)&&pos(v.issued)&&pos(v.expires)&&v.expires>v.issued&&v.expires-v.issued<=86400;
  try{
    if(!exact(expected,[...keys,"now"])||!exact(receipt,keys)||!identity(expected)||!identity(receipt)||!pos(expected.now))return fail("identity shape");
    if(bind.some(k=>expected[k]!==receipt[k]))return fail("identity mismatch");
    if(expected.now<expected.issued||expected.now>=expected.expires)return fail("expired or future");
    if(!Array.isArray(expected.harnesses)||!Array.isArray(receipt.harnesses)||expected.harnesses.length===0||expected.harnesses.length>256||receipt.harnesses.length!==expected.harnesses.length)return fail("harness inventory");
    const wanted=new Map(),seen=new Set();let total=0,passed=0,ignored=0,unknown=0,failed=0;
    for(const h of expected.harnesses){
      if(!exact(h,["id","binaryDigest","kind","cases"])||!name(h.id)||!["libtest","doctest","custom"].includes(h.kind)||(h.kind==="libtest"?!sha(h.binaryDigest):h.binaryDigest!==null)||wanted.has(h.id)||!Array.isArray(h.cases)||h.cases.length>10000)return fail("expected harness");
      if(h.kind!=="libtest"&&h.cases.length!==0)return fail("unsupported inventory");
      const cases=new Map();
      for(const c of h.cases){
        if(!exact(c,["name","ignored"])||!name(c.name)||typeof c.ignored!=="boolean"||cases.has(c.name))return fail("expected case");
        cases.set(c.name,c.ignored);
        if(++total>100000)return fail("case limit");
      }
      wanted.set(h.id,{...h,cases});
    }
    for(const h of receipt.harnesses){
      if(!exact(h,["id","binaryDigest","kind","exit","cases"])||!name(h.id)||seen.has(h.id)||!wanted.has(h.id)||!Array.isArray(h.cases))return fail("receipt harness");
      seen.add(h.id);const e=wanted.get(h.id);
      if(h.binaryDigest!==e.binaryDigest||h.kind!==e.kind||h.cases.length!==e.cases.size)return fail("harness binding");
      if(h.kind!=="libtest"){
        if(h.exit!==null)return fail("unsupported claim");
        unknown++;continue;
      }
      if(!Number.isSafeInteger(h.exit)||h.exit<0||h.exit>255)return fail("exit status");
      if(e.cases.size===0)unknown++;
      const seenCases=new Set();let harnessFailed=false;
      for(const c of h.cases){
        if(!exact(c,["name","status","outputDigest"])||!name(c.name)||seenCases.has(c.name)||!e.cases.has(c.name)||!sha(c.outputDigest))return fail("case binding");
        seenCases.add(c.name);
        if(e.cases.get(c.name)){
          if(c.status!=="IGNORED")return fail("ignored policy");
          ignored++;
        }else if(c.status==="PASS")passed++;
        else if(c.status==="FAIL"){failed++;harnessFailed=true;}
        else return fail("unexpected case status");
      }
      if(h.exit!==0||harnessFailed)failed+=harnessFailed?0:1;
    }
    return {state:failed?"FAILED_OBSERVATION":unknown||ignored||passed===0?"INCOMPLETE_OBSERVATION":"MATCHED_OBSERVATION_UNAUTHENTICATED",passed,ignored,unknown,failed,write:false};
  }catch(_){return fail("malformed observation");}
}
function tests(){
  const d="a".repeat(64),h="b".repeat(64);
  const e={tree:"1".repeat(40),toolchainDigest:d,environmentDigest:d,invocationDigest:d,host:"x86_64-unknown-linux-gnu",nonce:h,attempt:1,issued:100,expires:200,now:150,harnesses:[{id:"crate-a/lib",binaryDigest:d,kind:"libtest",cases:[{name:"test::a",ignored:false},{name:"test::b",ignored:false}]}]};
  const {now,...b}=e;const r={...b,harnesses:[{...e.harnesses[0],exit:0,cases:e.harnesses[0].cases.map(c=>({name:c.name,status:"PASS",outputDigest:d}))}]};
  let n=0;
  const test=(label,edit,want="REFUSED")=>{const x=JSON.parse(JSON.stringify(e)),y=JSON.parse(JSON.stringify(r));edit(x,y);const got=reconcile(x,y);if(got.state!==want||got.write!==false)throw Error(label+": "+JSON.stringify(got));n++};
  test("positive",()=>{},"MATCHED_OBSERVATION_UNAUTHENTICATED");
  for(const k of ["tree","toolchainDigest","environmentDigest","invocationDigest","host","nonce","attempt","issued","expires"])test("changed "+k,(x,y)=>{y[k]=k==="attempt"?2:k==="issued"?101:k==="expires"?201:"bad"});
  test("expired",x=>x.now=200);
  test("future",x=>x.now=99);
  test("unbounded freshness",(x,y)=>x.expires=y.expires=90000);
  test("empty",(x,y)=>{x.harnesses=[];y.harnesses=[]});
  test("missing harness",(x,y)=>y.harnesses.pop());
  test("duplicate harness",(x,y)=>{x.harnesses.push({...x.harnesses[0]});y.harnesses.push({...y.harnesses[0]})});
  test("extra harness",(x,y)=>y.harnesses.push(y.harnesses[0]));
  test("binary mismatch",(x,y)=>y.harnesses[0].binaryDigest=h);
  test("missing case",(x,y)=>y.harnesses[0].cases.pop());
  test("duplicate case",(x,y)=>y.harnesses[0].cases[1]=y.harnesses[0].cases[0]);
  test("duplicate expected",x=>x.harnesses[0].cases[1]=x.harnesses[0].cases[0]);
  test("foreign case",(x,y)=>y.harnesses[0].cases[0].name="test::z");
  test("skipped",(x,y)=>y.harnesses[0].cases[0].status="SKIPPED");
  test("unknown field",(x,y)=>y.verified=true);
  test("wrong output shape",(x,y)=>y.harnesses[0].cases[0].outputDigest="bad");
  test("ignored not reported",x=>x.harnesses[0].cases[0].ignored=true);
  test("ignored",(x,y)=>{x.harnesses[0].cases[0].ignored=true;y.harnesses[0].cases[0].status="IGNORED"},"INCOMPLETE_OBSERVATION");
  test("failed case",(x,y)=>y.harnesses[0].cases[0].status="FAIL","FAILED_OBSERVATION");
  test("nonzero exit",(x,y)=>y.harnesses[0].exit=1,"FAILED_OBSERVATION");
  test("no tests",(x,y)=>{x.harnesses[0].cases=[];y.harnesses[0].cases=[]},"INCOMPLETE_OBSERVATION");
  test("doctest unknown",(x,y)=>{x.harnesses.push({id:"docs",binaryDigest:null,kind:"doctest",cases:[]});y.harnesses.push({...x.harnesses[1],exit:null})},"INCOMPLETE_OBSERVATION");
  test("custom false success",(x,y)=>{x.harnesses.push({id:"custom",binaryDigest:null,kind:"custom",cases:[]});y.harnesses.push({...x.harnesses[1],exit:0})});
  test("ordering",(x,y)=>y.harnesses[0].cases.reverse(),"MATCHED_OBSERVATION_UNAUTHENTICATED");
  test("same test different harness",(x,y)=>{x.harnesses.push({...x.harnesses[0],id:"crate-b/lib"});y.harnesses.push({...y.harnesses[0],id:"crate-b/lib"})},"MATCHED_OBSERVATION_UNAUTHENTICATED");
  test("empty second harness",(x,y)=>{x.harnesses.push({id:"empty",binaryDigest:d,kind:"libtest",cases:[]});y.harnesses.push({...x.harnesses[1],exit:0})},"INCOMPLETE_OBSERVATION");
  test("unsupported invented binary",(x,y)=>{x.harnesses.push({id:"docs",binaryDigest:d,kind:"doctest",cases:[]});y.harnesses.push({...x.harnesses[1],exit:null})});
  return n;
}
console.log(`${tests()} synthetic controls passed`);
export {reconcile,tests};
