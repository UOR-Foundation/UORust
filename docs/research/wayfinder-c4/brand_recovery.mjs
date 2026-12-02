// #47: read-only preflight of a complete brand refresh. Never an admission decision.
import {execFileSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {fileURLToPath} from 'node:url';
const REPO='UOR-Foundation/UORust', WEBSITE='UOR-Foundation/website';
const FILES=['index.html','src/index.css','src/site/copy.ts','public/favicon.png'];
const LOCK='brand/foundation.lock', DERIVED=['app/src/Brand.lex.tex','brand/tokens.json'];
const oid=x=>typeof x==='string'&&/^[0-9a-f]{40}$/.test(x);
const digest=x=>typeof x==='string'&&/^[0-9a-f]{64}$/.test(x);
const exact=(x,keys)=>x&&typeof x==='object'&&!Array.isArray(x)&&Object.keys(x).sort().join('|')===keys.slice().sort().join('|');
async function verifyBrand(api,p){
 const stop=(state,reason,extra={})=>({state,reason,...extra,write:false,acceptance:false});
 if(!exact(p,['base','candidate','source'])||![p.base,p.candidate,p.source].every(oid)||p.base===p.candidate)return stop('REFUSED','invalid immutable policy');
 try{
  if(String(await api.id(REPO))!=='1454313193'||String(await api.id(WEBSITE))!=='1161645784')return stop('REFUSED','repository identity');
  if(await api.head(REPO)!==p.base)return stop('STALE_BASE','main changed');
  const d=await api.compare(REPO,p.base,p.candidate);
  if(!d||d.status!=='ahead'||d.ahead_by!==1||d.behind_by!==0||d.total_commits!==1||d.merge_base_commit?.sha!==p.base||d.too_large===true||!Array.isArray(d.files)||d.files.length>7)return stop('REFUSED','candidate ancestry or inventory');
  const allowed=new Set([LOCK,...DERIVED,...FILES.map(f=>'brand/foundation/'+f)]),seen=new Set();
  for(const f of d.files){if(!allowed.has(f.filename)||f.status!=='modified'||seen.has(f.filename))return stop('REFUSED','unexpected change');seen.add(f.filename);}
  if(![LOCK,...DERIVED].every(f=>seen.has(f)))return stop('REFUSED','incomplete brand bundle');
  const parse=async ref=>{
   const raw=api.utf8((await api.file(REPO,ref,LOCK)).bytes),v=JSON.parse(raw);
   if(JSON.stringify(v,null,2)+'\n'!==raw||!exact(v,['spec','about','source','files'])||v.spec!=='prism/brand-authority/1'||typeof v.about!=='string'||!exact(v.source,['repository','commit'])||v.source.repository!==WEBSITE||!oid(v.source.commit)||!Array.isArray(v.files)||v.files.length!==FILES.length||!v.files.every((f,i)=>exact(f,['path','sha256'])&&f.path===FILES[i]&&digest(f.sha256)))throw Error('lock format');
   return v;
  };
  const old=await parse(p.base),next=await parse(p.candidate);
  if(next.about!==old.about||next.source.commit!==p.source||old.source.commit===p.source)return stop('REFUSED','source pin mismatch');
  const l=await api.compare(WEBSITE,old.source.commit,p.source);
  if(!l||l.status!=='ahead'||l.behind_by!==0||!Number.isSafeInteger(l.ahead_by)||l.ahead_by<=0||l.merge_base_commit?.sha!==old.source.commit)return stop('REFUSED','upstream ancestry');
  const assets=[];
  for(let i=0;i<FILES.length;i++){
   const f=FILES[i],name='brand/foundation/'+f;
   const [a,b]=await Promise.all([api.file(REPO,p.candidate,name),api.file(WEBSITE,p.source,f)]);
   if(![a,b].every(x=>x&&oid(x.blob)&&x.bytes&&x.bytes.length<=4*1024*1024)||a.blob!==b.blob||!api.equal(a.bytes,b.bytes)||api.hash(a.bytes)!==next.files[i].sha256)return stop('REFUSED','source bytes or lock digest mismatch: '+f);
   if(seen.has(name)!==(old.files[i].sha256!==next.files[i].sha256))return stop('REFUSED','lock delta mismatch: '+f);
   assets.push({path:f,blob:a.blob,sha256:next.files[i].sha256});
  }
  for(const f of DERIVED){const b=await api.file(REPO,p.candidate,f);if(!oid(b.blob)||!api.utf8(b.bytes).includes(p.source))return stop('REFUSED','derived reference mismatch: '+f);}
  if(await api.head(REPO)!==p.base)return stop('STALE_BASE','main moved during verification');
  return stop('BRAND_SOURCE_VERIFIED','source copies and lock verified; full tree/mode, derivation, SDK and approval checks remain',{base:p.base,candidate:p.candidate,source:p.source,paths:[...seen].sort(),assets});
 }catch{return stop('REFUSED','acquisition or format failure');}
}
function get(endpoint){return JSON.parse(execFileSync('gh',['api','--hostname','github.com','--method','GET',endpoint],{encoding:'utf8',timeout:45000,maxBuffer:8*1024*1024,stdio:['ignore','pipe','pipe']}));}
const native={id:async r=>get('repos/'+r).id,head:async r=>get('repos/'+r+'/git/ref/heads/main').object.sha,compare:async(r,b,h)=>get('repos/'+r+'/compare/'+b+'...'+h),file:async(r,ref,p)=>{const x=get('repos/'+r+'/contents/'+p+'?ref='+ref);if(x.type!=='file'||x.path!==p||x.encoding!=='base64'||!Number.isSafeInteger(x.size)||x.size<0||x.size>4*1024*1024)throw Error('unexpected file');const bytes=Buffer.from(x.content,'base64');if(bytes.length!==x.size)throw Error('size mismatch');return {blob:x.sha,bytes};},hash:b=>createHash('sha256').update(b).digest('hex'),equal:(a,b)=>a.equals(b),utf8:b=>new TextDecoder('utf-8',{fatal:true}).decode(b)};
if(process.argv[1]&&fileURLToPath(import.meta.url)===process.argv[1]){const [base,candidate,source]=process.argv.slice(2);if(process.argv.length!==5){console.error('usage: node brand_recovery.mjs <base> <candidate> <approved-source>');process.exitCode=2;}else{const v=await verifyBrand(native,{base,candidate,source});console.log(JSON.stringify(v,null,2));process.exitCode=v.state==='BRAND_SOURCE_VERIFIED'?0:1;}}
export {verifyBrand};
