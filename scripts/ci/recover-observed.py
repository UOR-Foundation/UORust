"""Recover proof diagnostics and an exact trial, never a verdict."""
import hashlib
import json
import shutil
import sys
import tarfile
import zipfile
from pathlib import Path, PurePosixPath

ARCHIVE = '6cf8ff2e0ad9118581fc554b1427021fa3f835faa266ae6715f1908f0d58cad9'
SOURCE = 'a59dfc02ecc7200e50f38201c5b05e77468c24ab'
TREE = '822f3419027c281d36796ef77dae7eebe8355071'
BASE = 'f4332bf073b45ec8c9fda44ca98deff353cdb37f'
CHECK = 'call-adje8woo'
VERIFY = 'call-flsnhp_5'
REAL = '5ffeb81962a84821cd3630e7599b469c49076696f3a4c60910ac82e65d253ee6'
SMALL = {'identity.txt', 'pre-proof-tree.txt', 'producer.txt', 'locks.sha256', 'outcomes.txt', 'process-samples.log', 'prove.log', 'mir.log', 'mir-inputs.sha256', 'checkpoint-verdicts.toml', 'pre-proof-verdicts.toml', 'checkpoints.sha256', 'generated-tree.txt', 'generated-paths.txt', 'proof-inputs.sha256', 'real-version.txt', 'wrapped-version.txt'}


def need(ok, message):
    if not ok:
        raise ValueError(message)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def file_digest(path):
    with path.open('rb') as f:
        return hashlib.file_digest(f, 'sha256').hexdigest()


def safe(name):
    p = PurePosixPath(name)
    need(not p.is_absolute() and '..' not in p.parts and p.parts, 'unsafe path: '+name)
    return p


def recover(archive, out):
    need(file_digest(archive) == ARCHIVE, 'archive checksum mismatch')
    out.mkdir(parents=True, exist_ok=False)
    trial = out / 'trial'
    trial.mkdir()
    with zipfile.ZipFile(archive) as z:
        names = z.namelist()
        need(len(names) == len(set(names)), 'duplicate zip member')
        need(z.read('identity.txt').decode().splitlines() == [SOURCE,TREE,BASE], 'wrong source identity')
        need(z.read('pre-proof-tree.txt').decode().strip() == '4a4c87f185267752619fe35752c6f5a24944a16c', 'wrong pre-proof tree')
        need(z.read('outcomes.txt').decode().splitlines() == ['recover=success','mir=success','proof=failure','finish=skipped','acceptance=false'], 'unexpected outcomes')
        producer = dict(line.split('=',1) for line in z.read('producer.txt').decode().splitlines())
        need(producer['run']=='47598356956' and producer['attempt']=='1' and producer['workflow']=='7a479998b60100d86d4c52957b1e3032da77bc7f', 'wrong producer')
        need(z.read('checkpoint-verdicts.toml') == z.read('pre-proof-verdicts.toml'), 'verdict state changed; investigate')
        for name in names:
            if name.endswith('/') or not (name in SMALL or name.startswith('trace/')):
                continue
            p = out.joinpath(*safe(name).parts)
            need(z.getinfo(name).file_size <= 32*1024*1024, 'oversized diagnostic: '+name)
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes(z.read(name))
        def read_call(call, filename):
            return z.read('trace/'+call+'/'+filename)
        check = json.loads(read_call(CHECK,'inputs.json'))
        verify = json.loads(read_call(VERIFY,'inputs.json'))
        cr = json.loads(read_call(CHECK,'result.json'))
        vr = json.loads(read_call(VERIFY,'result.json'))
        for c,r,phase,call in [(check,cr,'check',CHECK),(verify,vr,'verify',VERIFY)]:
            need(c['phase']==r['phase']==phase and c['call']==r['call']==call and c['real_sha256']==REAL, 'wrong call identity')
            need(c['argv']==[phase,'src/Behavior.lex.tex','--diagnostic-format','json'], 'wrong argv')
            for filename,field in [('stdout.json','stdout_sha256'),('stderr.log','stderr_sha256')]:
                need(digest(read_call(call,filename))==r[field], 'receipt digest mismatch')
        need(cr['exit_code']==0 and cr['interrupted'] is None and json.loads(read_call(CHECK,'stdout.json'))['success'] is True, 'check not successful')
        need(vr['exit_code']==124 and vr['interrupted']=='TimeoutExpired' and read_call(VERIFY,'stdout.json')==b'', 'verify not interrupted as expected')
        expected = verify['input_sha256']
        tarhash = z.read('proof-inputs.sha256').decode().split()[0]
        with z.open('proof-inputs.tar.gz') as f:
            need(hashlib.file_digest(f,'sha256').hexdigest()==tarhash, 'capture tar digest mismatch')
        actual = {}
        with z.open('proof-inputs.tar.gz') as f, tarfile.open(fileobj=f, mode='r|gz') as t:
            for m in t:
                p = safe(m.name)
                if p.parts[0]!='mir-prove' or m.isdir():
                    continue
                need(m.isfile() and len(p.parts)>1, 'nonregular trial member')
                name = PurePosixPath(*p.parts[1:]).as_posix()
                if name=='uorust-proof-result.json':
                    continue
                need(name not in actual and name in expected, 'unexpected or duplicate trial member '+name)
                dest = trial.joinpath(*safe(name).parts)
                dest.parent.mkdir(parents=True,exist_ok=True)
                with t.extractfile(m) as src, dest.open('xb') as dst:
                    shutil.copyfileobj(src,dst)
                actual[name]=file_digest(dest)
                need(actual[name]==expected[name], 'trial input mismatch '+name)
        need(actual==expected, 'incomplete exact trial')
        need((trial/'src/Behavior.lex.tex').read_bytes()==read_call(VERIFY,'Behavior.lex.tex'), 'Behavior bytes changed')
    result = {'check_seconds':cr['elapsed_seconds'],'verify_seconds':vr['elapsed_seconds'],'verify_outcome':'interrupted','trial_files':len(actual),'trial_bytes':sum(p.stat().st_size for p in trial.rglob('*') if p.is_file()),'check_verify_same_input':check['input_sha256']==expected,'workspace_verdicts_changed':False,'acceptance':False}
    (out/'recovery.json').write_text(json.dumps(result,indent=2)+'\n')
    print(json.dumps(result,sort_keys=True))
    print('Last process samples (raw CPU-time and state, not inferred utilization):')
    print('\n'.join((out/'process-samples.log').read_text().splitlines()[-80:]))


if __name__=='__main__':
    if len(sys.argv)!=3:
        raise SystemExit('usage: recover-observed.py ARCHIVE OUTPUT_DIRECTORY')
    recover(*map(Path,sys.argv[1:]))
