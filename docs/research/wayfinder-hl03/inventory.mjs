import {resolve} from 'node:path';
import {fileURLToPath} from 'node:url';

// HL-03 research adapter: parse captured Cargo test-build events and independently collected libtest listings.
// No subprocesses, file reads, digest recomputation, authentication or acceptance. Host supplies observations and explicit doctest obligations.
// Custom/doctest cases stay unknown; benchmark listings refuse. A successful parse never proves native execution.
// Run synthetic controls: node inventory.mjs
function parseCargo(text) {
  if (typeof text !== "string" || text.length > 32*1024*1024) throw Error("invalid Cargo stream");
  const lines = text.trimEnd().split(/\r?\n/);
  const artifacts = new Map();
  let finished = false;
  for (const line of lines) {
    const row = JSON.parse(line);
    if (!row || typeof row.reason !== "string" || finished) throw Error("invalid Cargo event order");
    if (row.reason === "build-finished") {
      if (row.success !== true) throw Error("Cargo build failed");
      finished = true;
    } else if (row.reason === "compiler-artifact") {
      if (!row.profile || typeof row.profile.test !== "boolean") throw Error("artifact profile missing");
      if (row.profile.test && row.executable !== null) {
        if (typeof row.executable !== "string" || !row.executable || typeof row.package_id !== "string" ||
            !row.target || typeof row.target.name !== "string" || !Array.isArray(row.target.kind) ||
            !row.target.kind.length || !row.target.kind.every(k => typeof k === "string")) throw Error("invalid test artifact");
        if (artifacts.has(row.executable)) throw Error("duplicate executable");
        artifacts.set(row.executable, {packageId:row.package_id,target:row.target.name,targetKinds:row.target.kind});
      }
    } else if (!["compiler-message","build-script-executed"].includes(row.reason)) {
      throw Error("unknown Cargo event");
    }
  }
  if (!finished || !artifacts.size) throw Error("incomplete Cargo inventory");
  return artifacts;
}

function parseListing(text) {
  if (typeof text !== "string" || text.length > 8*1024*1024) throw Error("invalid libtest listing");
  const cases = new Set();
  let footer = false;
  for (const line of text.split(/\r?\n/)) {
    if (!line) continue;
    if (footer) throw Error("data after listing summary");
    const summary = /^(\d+) tests?, (\d+) benchmarks?$/.exec(line);
    if (summary) {
      if (Number(summary[1]) !== cases.size || Number(summary[2]) !== 0) throw Error("listing summary mismatch or benchmarks");
      footer = true;
      continue;
    }
    const match = /^(.+): test$/.exec(line);
    if (!match || match[1].length > 512 || /[\u0000-\u001f\u007f]/.test(match[1])) throw Error("unsupported libtest listing");
    if (cases.has(match[1])) throw Error("duplicate test name");
    cases.add(match[1]);
    if (cases.size > 10000) throw Error("test inventory limit");
  }
  return cases;
}

function inventory(cargoJsonl, observations, doctests) {
  const artifacts = parseCargo(cargoJsonl);
  const validId = x=>typeof x==="string" && x.length>0 && x.length<=512 && !/[\u0000-\u001f\u007f]/.test(x);
  if (!Array.isArray(observations) || observations.length !== artifacts.size || !Array.isArray(doctests)) throw Error("missing or extra inventory");
  if (!doctests.length) throw Error("explicit doctest accounting required; unknown is not absent");
  if (observations.length+doctests.length>256) throw Error("harness inventory limit");
  const ids=new Set(), seen=new Set(), harnesses=[], provenance=[];
  let total=0;
  for (const o of observations) {
    if (!o || !validId(o.id) || ids.has(o.id) || seen.has(o.executable) || !artifacts.has(o.executable)) throw Error("unbound or duplicate observation");
    ids.add(o.id); seen.add(o.executable);
    if (!["libtest","custom"].includes(o.kind)) throw Error("explicit harness classification required");
    const artifact = artifacts.get(o.executable);
    if (o.kind==="custom") {
      if (o.list!==undefined || o.ignored!==undefined || o.listExit!==undefined || o.ignoredExit!==undefined) throw Error("custom harness cannot claim libtest listing");
      harnesses.push({id:o.id,kind:"custom",binaryDigest:null,cases:[]});
    } else {
      if (typeof o.binaryDigest!=="string" || !/^[0-9a-f]{64}$/.test(o.binaryDigest) || o.listExit!==0 || o.ignoredExit!==0) throw Error("binary identity or listing failure");
      const all=parseListing(o.list), ignored=parseListing(o.ignored);
      if ([...ignored].some(n=>!all.has(n))) throw Error("ignored test missing from full listing");
      total+=all.size;
      if (total>100000) throw Error("total inventory limit");
      harnesses.push({id:o.id,kind:"libtest",binaryDigest:o.binaryDigest,cases:[...all].sort().map(name=>({name,ignored:ignored.has(name)}))});
    }
    provenance.push({id:o.id,executable:o.executable,...artifact});
  }
  for (const d of doctests) {
    if (!d || !validId(d.id) || ids.has(d.id)) throw Error("duplicate or invalid doctest obligation");
    ids.add(d.id);
    harnesses.push({id:d.id,kind:"doctest",binaryDigest:null,cases:[]});
  }
  harnesses.sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0);
  provenance.sort((a,b)=>a.id<b.id?-1:a.id>b.id?1:0);
  return {state:"DISCOVERY_OBSERVATION_UNAUTHENTICATED",harnesses,provenance,total,write:false,complete:false};
}

function tests() {
  const a={reason:"compiler-artifact",profile:{test:true},package_id:"pkg 0.1.0",target:{name:"pkg",kind:["lib"]},executable:"/tmp/test-a"};
  const finish={reason:"build-finished",success:true};
  const stream=(...events)=>events.map(e=>JSON.stringify(e)).join("\n")+"\n";
  const good={id:"pkg/lib",kind:"libtest",executable:a.executable,binaryDigest:"a".repeat(64),listExit:0,ignoredExit:0,list:"m::a: test\nm::b: test\n2 tests, 0 benchmarks\n",ignored:"m::b: test\n1 test, 0 benchmarks\n"};
  const docs=[{id:"pkg/doc"}];
  let count=0;
  const assert=(condition,msg)=>{if(!condition)throw Error(msg);};
  const positive=(name,fn)=>{fn();count++;};
  const negative=(name,fn)=>{let failed=false;try{fn();}catch{failed=true;}assert(failed,name);count++;};
  const run=(o=[good],s=stream(a,finish),d=docs)=>inventory(s,o,d);
  positive("normal",()=>{const r=run();assert(r.total===2 && r.harnesses[1].cases[1].ignored && !r.complete && !r.write,"normal");});
  positive("terse no summary",()=>assert(run([{...good,list:"m::a: test\n",ignored:""}]).total===1,"terse"));
  positive("empty explicit",()=>assert(run([{...good,list:"0 tests, 0 benchmarks\n",ignored:"0 tests, 0 benchmarks\n"}]).total===0,"empty"));
  positive("custom explicit",()=>assert(run([{id:"pkg/lib",kind:"custom",executable:a.executable}]).harnesses[1].kind==="custom","custom"));
  positive("normal dependency ignored",()=>assert(run([good],stream({...a,profile:{test:false},executable:"/tmp/dep"},a,finish)).total===2,"dependency"));
  positive("same test separate harness",()=>assert(run([good,{...good,id:"other",executable:"/tmp/test-b"}],stream(a,{...a,executable:"/tmp/test-b"},finish)).total===4,"separate"));
  negative("failed Cargo",()=>run([good],stream(a,{...finish,success:false})));
  negative("no terminal build event",()=>run([good],stream(a)));
  negative("events after terminal",()=>run([good],stream(a,finish,a)));
  negative("duplicate artifact",()=>run([good],stream(a,a,finish)));
  negative("unknown event",()=>run([good],stream(a,{reason:"unexpected"},finish)));
  negative("missing executable profile",()=>run([good],stream({...a,profile:{}},finish)));
  negative("missing observation",()=>run([]));
  negative("wrong executable",()=>run([{...good,executable:"foreign"}]));
  negative("missing digest",()=>run([{...good,binaryDigest:null}]));
  negative("listing exit",()=>run([{...good,listExit:1}]));
  negative("ignored exit",()=>run([{...good,ignoredExit:1}]));
  negative("duplicate name",()=>run([{...good,list:"m::a: test\nm::a: test\n"}]));
  negative("foreign ignored test",()=>run([{...good,ignored:"m::x: test\n"}]));
  negative("wrong count",()=>run([{...good,list:"m::a: test\n9 tests, 0 benchmarks\n"}]));
  negative("benchmark not silently dropped",()=>run([{...good,list:"m::a: benchmark\n"}]));
  negative("unexpected line",()=>run([{...good,list:"unexpected\n"}]));
  negative("after footer",()=>run([{...good,list:"0 tests, 0 benchmarks\nm::a: test\n"}]));
  negative("missing doctest accounting",()=>run([good],stream(a,finish),[]));
  negative("duplicate obligation",()=>run([good],stream(a,finish),[{id:good.id}]));
  negative("unclassified",()=>run([{...good,kind:"unknown"}]));
  negative("custom with listing",()=>run([{...good,kind:"custom"}]));
  negative("duplicate observation",()=>run([good,good],stream(a,{...a,executable:"/tmp/test-b"},finish)));
  return count;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  console.log(`${tests()} inventory controls passed`);
}
export {inventory,parseCargo,parseListing,tests};
