// HL-02 research-only native/evaluator observation preflight; no execution or proof.
// Independent manifest must enumerate exact intended cases and scalar output widths.
// This is a deliberately narrow scalar protocol (integer/float bit patterns and bool).
// Evaluator output must be produced by a separate adapter; this is NOT an evaluator.
// No acceptance claim: source/host/toolchain/flags, original oracle, exit statuses,
// stdout bytes, signatures and theorem verification must be bound independently.
// Panic, unbuilt and unsupported are never successful value comparisons.
// Run: node observation.mjs. Limits are provisional, not production policy.
function compareObservations(spec,native,evaluator){
 const reject=reason=>({state:"REFUSED",reason,write:false});
 const exact=(x,ks)=>x!==null&&typeof x==="object"&&!Array.isArray(x)&&Object.keys(x).length===ks.length&&ks.every(k=>Object.hasOwn(x,k));
 const MAX_CASES=10000, MAX_TEXT=2*1024*1024;
 try{
  if(!exact(spec,["debug","overflow","cases"])||typeof spec.debug!=="boolean"||typeof spec.overflow!=="boolean"||!Array.isArray(spec.cases)||!spec.cases.length||spec.cases.length>MAX_CASES)return reject("inventory shape");
  const cases=new Map();
  for(const c of spec.cases){
   if(!exact(c,["id","kind","bits"])||!Number.isSafeInteger(c.id)||c.id<0||cases.has(c.id)||!["bool","bits"].includes(c.kind)||(c.kind==="bool"?c.bits!==1:![8,16,32,64,128].includes(c.bits)))return reject("case schema");
   cases.set(c.id,c);
  }
  const parse=(raw,side)=>{
   if(typeof raw!=="string"||!raw.length||raw.length>MAX_TEXT)throw Error(side+" text");
   const lines=raw.replace(/\r\n/g,"\n").split("\n");
   if(lines.at(-1)==="")lines.pop();
   if(lines.shift()!==`checks ${spec.debug} ${spec.overflow}`)throw Error(side+" checks");
   if(lines.length!==cases.size)throw Error(side+" inventory size");
   const values=new Map();
   for(const line of lines){
    const m=/^(0|[1-9][0-9]{0,15}) (true|false|panic|unbuilt|unsupported|0|[1-9][0-9]{0,38})$/.exec(line);
    if(!m)throw Error(side+" syntax");
    const id=Number(m[1]),v=m[2],c=cases.get(id);
    if(!Number.isSafeInteger(id)||!c||values.has(id))throw Error(side+" case identity");
    if(v==="unsupported"&&side==="native")throw Error("native unsupported status");
    if(v==="unbuilt"&&side==="evaluator")throw Error("evaluator unbuilt status");
    if(!["panic","unbuilt","unsupported"].includes(v)){
     if(c.kind==="bool"){if(v!=="true"&&v!=="false")throw Error(side+" boolean");}
     else if(!/^[0-9]+$/.test(v)||BigInt(v)>=(1n<<BigInt(c.bits)))throw Error(side+" bits");
    }
    values.set(id,v);
   }
   return values;
  };
  const a=parse(native,"native"),b=parse(evaluator,"evaluator");
  const counts={expected:cases.size,matched:0,mismatch:0,unbuilt:0,unsupported:0,panic:0};let firstMismatch=null;
  for(const c of spec.cases){
   const x=a.get(c.id),y=b.get(c.id);
   if(x==="unbuilt")counts.unbuilt++;
   else if(y==="unsupported")counts.unsupported++;
   else if(x==="panic"&&y==="panic")counts.panic++;
   else if(x!==y){counts.mismatch++;if(firstMismatch===null)firstMismatch={id:c.id,native:x,evaluator:y};}
   else counts.matched++;
  }
  return {state:counts.mismatch?"MISMATCH":counts.matched===counts.expected?"MATCHED_VALUES_ONLY_UNVERIFIED":"INCOMPLETE_OBSERVATION",...counts,firstMismatch,write:false};
 }catch(e){return reject(e.message);}
}
function selftest(){
 const spec={debug:true,overflow:true,cases:[{id:0,kind:"bool",bits:1},{id:1,kind:"bits",bits:8},{id:2,kind:"bits",bits:128}]};
 const prefix="checks true true\n",max="340282366920938463463374607431768211455",ok=prefix+"0 true\n1 255\n2 "+max+"\n";
 let n=0;
 const test=(name,s,a,b,want,field,value)=>{const x=compareObservations(s,a,b);if(x.state!==want||x.write!==false||(field&&x[field]!==value))throw Error(name+":"+JSON.stringify(x));n++;};
 test("matched",spec,ok,ok,"MATCHED_VALUES_ONLY_UNVERIFIED","matched",3);
 test("reordered",spec,ok,prefix+"2 "+max+"\n0 true\n1 255\n","MATCHED_VALUES_ONLY_UNVERIFIED");
 test("CRLF",spec,ok,ok.replace(/\n/g,"\r\n"),"MATCHED_VALUES_ONLY_UNVERIFIED");
 test("wrong value",spec,ok,ok.replace("255","254"),"MISMATCH","mismatch",1);
 test("unexpected panic",spec,ok,ok.replace("255","panic"),"MISMATCH");
 test("matched panic not admitted",spec,ok.replace("255","panic"),ok.replace("255","panic"),"INCOMPLETE_OBSERVATION","panic",1);
 test("unbuilt",spec,ok.replace("255","unbuilt"),ok,"INCOMPLETE_OBSERVATION","unbuilt",1);
 test("unsupported",spec,ok,ok.replace("255","unsupported"),"INCOMPLETE_OBSERVATION","unsupported",1);
 for(const bad of [ok.replace("0 true","0 maybe"),ok.replace("0 true","0 1"),ok.replace("1 255","1 256"),ok.replace(max,"340282366920938463463374607431768211456"),ok.replace("1 255","1 -1"),ok.replace("1 255","1 0255"),ok.replace("1 255","01 255"),ok.replace("1 255","0 true"),ok.replace("1 255","9 255"),ok.replace("1 255\n",""),ok+"3 0\n",ok+"garbage\n",ok.replace("checks true true","checks false true"),ok.replace("checks true true","checks true garbage"),ok.replace("1 255","1  255"),ok+"\n",ok.replace("1 255","1 unsupported")])test("native malformed",spec,bad,ok,"REFUSED");
 test("evaluator unbuilt",spec,ok,ok.replace("255","unbuilt"),"REFUSED");
 test("empty spec",{...spec,cases:[]},prefix,prefix,"REFUSED");
 test("duplicate spec",{...spec,cases:[spec.cases[0],spec.cases[0]]},ok,ok,"REFUSED");
 test("invalid width",{...spec,cases:[{id:0,kind:"bits",bits:7}]},ok,ok,"REFUSED");
 test("invalid flags",{...spec,debug:"true"},ok,ok,"REFUSED");
 test("missing spec",null,ok,ok,"REFUSED");
 test("oversized raw",spec,"x".repeat(2*1024*1024+1),ok,"REFUSED");
 return n;
}
console.log(`${selftest()} synthetic controls passed`);
export {compareObservations,selftest};
