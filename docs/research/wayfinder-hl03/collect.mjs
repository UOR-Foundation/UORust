// Research-only: native discovery on trusted local build artifacts; not a sandbox, test runner, authenticated receipt or release gate.
// Never run on untrusted PR code or with secrets. Caller controls build custody and classification. stdout is an observation, not acceptance.
import {parseCargo,inventory} from './inventory.mjs';
import {createHash} from 'node:crypto';
import {readFileSync,statSync,realpathSync,openSync,fstatSync,readSync,closeSync} from 'node:fs';
import {isAbsolute,relative,resolve,sep} from 'node:path';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';

function collect(cargo, manifest, io) {
  const exact=(v,keys)=>v!==null&&typeof v==="object"&&!Array.isArray(v)&&Object.keys(v).length===keys.length&&keys.every(k=>Object.hasOwn(v,k));
  const name=x=>typeof x==="string"&&x.length>0&&x.length<=512&&!/[\u0000-\u001f\u007f]/.test(x);
  const digest=x=>typeof x==="string"&&/^[0-9a-f]{64}$/.test(x);
  if(!exact(manifest,["buildExit","harnesses","doctests"])||manifest.buildExit!==0||!Array.isArray(manifest.harnesses)||!Array.isArray(manifest.doctests)||!manifest.doctests.length) throw Error("manifest or Cargo exit invalid");
  const artifacts=parseCargo(cargo);
  if(manifest.harnesses.length!==artifacts.size||manifest.harnesses.length+manifest.doctests.length>256) throw Error("manifest inventory mismatch");
  const seen=new Set(), ids=new Set(), resolved=new Set(), plan=[];
  for(const d of manifest.doctests){
    if(!exact(d,["id"])||!name(d.id)||ids.has(d.id))throw Error("invalid doctest obligation");
    ids.add(d.id);
  }
  // Validate every manifest row and resolved path before starting any process.
  for(const h of manifest.harnesses){
    if(!exact(h,["id","kind","executable"])||!name(h.id)||ids.has(h.id)||seen.has(h.executable)||!artifacts.has(h.executable)||!["libtest","custom"].includes(h.kind))throw Error("invalid harness classification");
    const file=io.resolve(h.executable);
    if(typeof file!=="string"||resolved.has(file))throw Error("aliased executable");
    seen.add(h.executable);ids.add(h.id);resolved.add(file);
    plan.push({h,file});
  }
  let bytes=0;
  const observations=[],captures=[];
  for(const {h,file} of plan){
    const before=io.hash(file);
    if(!digest(before))throw Error("invalid binary digest");
    if(h.kind==="custom"){
      captures.push({id:h.id,binaryDigest:before,discovery:"NOT_RUN_CUSTOM"});
      observations.push({...h});continue;
    }
    const all=io.list(file,["--list"]);
    const ignored=io.list(file,["--list","--ignored"]);
    for(const result of [all,ignored]){
      if(!result||result.exit!==0||typeof result.stdout!=="string"||typeof result.stderr!=="string")throw Error("libtest discovery failed");
      if(!/^\d+ tests?, \d+ benchmarks?\r?$/m.test(result.stdout))throw Error("missing libtest listing footer");
      bytes+=result.stdout.length+result.stderr.length;
      if(bytes>32*1024*1024)throw Error("aggregate capture limit");
    }
    if(io.resolve(h.executable)!==file||io.hash(file)!==before)throw Error("executable changed during discovery");
    observations.push({...h,binaryDigest:before,listExit:all.exit,ignoredExit:ignored.exit,list:all.stdout,ignored:ignored.stdout});
    captures.push({id:h.id,binaryDigest:before,all,ignored});
  }
  const result=inventory(cargo,observations,manifest.doctests);
  return {schema:"uor/hl03-native-discovery/1",state:result.state,complete:false,write:false,inventory:result,captures};
}

function controls(){
  const a={reason:"compiler-artifact",profile:{test:true},package_id:"p",target:{name:"p",kind:["lib"]},executable:"/target/a"};
  const b={...a,executable:"/target/b"};
  const stream=(...rows)=>[...rows,{reason:"build-finished",success:true}].map(JSON.stringify).join("\n");
  const m={buildExit:0,harnesses:[{id:"a",kind:"libtest",executable:a.executable},{id:"b",kind:"custom",executable:b.executable}],doctests:[{id:"doc"}]};
  let n=0;
  const test=(label,edit,expected)=>{
    const manifest=JSON.parse(JSON.stringify(m)), calls=[];
    let cargo=stream(a,b);
    const io={resolve:p=>p,hash:p=>"a".repeat(64),list:(p,args)=>{calls.push([p,args]);return {exit:0,stdout:args.includes("--ignored")?"0 tests, 0 benchmarks\n":"test_a: test\n1 test, 0 benchmarks\n",stderr:""};}};
    const setCargo=x=>cargo=x;
    edit(manifest,io,setCargo);
    let result,error;try{result=collect(cargo,manifest,io);}catch(e){error=e;}
    if(expected==="ok"){
      if(error||result.inventory.total!==1||result.complete!==false||result.captures[1].discovery!=="NOT_RUN_CUSTOM"||calls.length!==2||calls.some(c=>c[0]!==a.executable))throw Error(label+": "+(error||JSON.stringify(result)));
    }else if(!error||!String(error.message).includes(expected))throw Error(label+": "+(error||"unexpected success"));
    if(["invalid harness classification","aliased executable","invalid doctest obligation","manifest inventory mismatch","manifest or Cargo exit invalid"].includes(expected)&&calls.length)throw Error(label+": discovery before preflight");
    n++;
  };
  test("positive",()=>{},"ok");
  test("failed Cargo",m=>m.buildExit=1,"manifest or Cargo exit invalid");
  test("no docs",m=>m.doctests=[],"manifest or Cargo exit invalid");
  test("duplicate docs",m=>m.doctests.push({id:"doc"}),"invalid doctest obligation");
  test("missing harness",m=>m.harnesses.pop(),"manifest inventory mismatch");
  test("unclassified",m=>m.harnesses[1].kind="unknown","invalid harness classification");
  test("foreign executable",m=>m.harnesses[1].executable="/target/foreign","invalid harness classification");
  test("duplicate id",m=>m.harnesses[1].id="a","invalid harness classification");
  test("path alias",(m,io)=>io.resolve=()=>"/same","aliased executable");
  test("bad digest",(m,io)=>io.hash=()=>"bad","invalid binary digest");
  test("failed listing",(m,io)=>io.list=()=>({exit:1,stdout:"",stderr:"failed"}),"libtest discovery failed");
  test("empty listing",(m,io)=>io.list=()=>({exit:0,stdout:"",stderr:""}),"missing libtest listing footer");
  test("invalid footer",(m,io)=>io.list=()=>({exit:0,stdout:"9 tests, 0 benchmarks\n",stderr:""}),"listing summary mismatch");
  test("changed executable",(m,io)=>{let i=0;io.hash=()=> (++i===1?"a":"b").repeat(64);},"executable changed");
  test("changed path",(m,io)=>{let i=0;io.resolve=p=> (++i>2?p+"changed":p);},"executable changed");
  test("foreign ignored",(m,io)=>io.list=(p,args)=>({exit:0,stdout:args.includes("--ignored")?"other: test\n1 test, 0 benchmarks\n":"test_a: test\n1 test, 0 benchmarks\n",stderr:""}),"ignored test missing");
  return n;
}

function readBounded(file,limit) {
  if(!statSync(file).isFile()||statSync(file).size>limit)throw Error("input file invalid or oversized");
  const bytes=readFileSync(file);
  if(bytes.length>limit)throw Error("input exceeded limit");
  return bytes;
}
function hashFile(file) {
  const fd=openSync(file,"r");
  try {
    const s=fstatSync(fd);
    if(!s.isFile()||s.size>1024*1024*1024)throw Error("binary invalid or oversized");
    const hash=createHash("sha256"),buf=Buffer.alloc(1024*1024);
    let total=0,n;
    while((n=readSync(fd,buf,0,buf.length,null))>0){
      total+=n;if(total>s.size)throw Error("binary grew while hashing");
      hash.update(buf.subarray(0,n));
    }
    if(total!==s.size)throw Error("binary shrank while hashing");
    return hash.digest("hex");
  }finally{closeSync(fd);}
}
function host(cargoPath,manifestPath,targetPath){
  const root=realpathSync(targetPath);
  if(!statSync(root).isDirectory())throw Error("target is not a directory");
  const cargoBytes=readBounded(cargoPath,32*1024*1024),manifestBytes=readBounded(manifestPath,1024*1024);
  const decode=b=>new TextDecoder("utf-8",{fatal:true}).decode(b);
  const result=collect(decode(cargoBytes),JSON.parse(decode(manifestBytes)),{
    resolve:p=>{
      if(!isAbsolute(p))throw Error("Cargo executable must be absolute");
      const real=realpathSync(p),rel=relative(root,real);
      if(!rel||rel===".."||rel.startsWith(".."+sep)||isAbsolute(rel)||!statSync(real).isFile())throw Error("executable outside trusted target");
      return real;
    },
    hash:hashFile,
    list:(file,args)=>{
      const p=spawnSync(file,args,{shell:false,encoding:null,timeout:30000,maxBuffer:8*1024*1024,windowsHide:true});
      if(p.error||p.signal||p.status!==0)throw Error("libtest process failed or exceeded bounds");
      return {exit:p.status,stdout:decode(p.stdout),stderr:decode(p.stderr)};
    }
  });
  const sha=b=>createHash("sha256").update(b).digest("hex");
  return {...result,cargoSha256:sha(cargoBytes),manifestSha256:sha(manifestBytes)};
}
if(process.argv[1]&&resolve(process.argv[1])===fileURLToPath(import.meta.url)){
  try {
    const args=process.argv.slice(2);
    if(args.length===1&&args[0]==="--self-test")console.log(controls()+" collector controls passed");
    else if(args.length===4&&args[0]==="--trusted-local-executables")console.log(JSON.stringify(host(...args.slice(1)),null,2));
    else throw Error("usage: node collect.mjs --self-test OR --trusted-local-executables cargo.jsonl manifest.json target-directory");
  }catch(e){console.error("REFUSED: "+e.message);process.exitCode=1;}
}
export {collect,controls,host};
