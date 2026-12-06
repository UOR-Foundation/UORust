"""Recover the exact observed verifier input; never admit proof verdicts."""
import hashlib
import json
import sys
import zipfile
from pathlib import Path, PurePosixPath

ARCHIVE = '97f5cf137d126986e7fbee307ac0a5bafb5a0710f4015276b5791dd5f95752d1'
REAL = '5ffeb81962a84821cd3630e7599b469c49076696f3a4c60910ac82e65d253ee6'


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def recover(archive, out):
    need(hashlib.sha256(archive.read_bytes()).hexdigest() == ARCHIVE, 'archive checksum mismatch')
    with zipfile.ZipFile(archive) as z:
        need(len(z.namelist()) == len(set(z.namelist())), 'duplicate archive entry')
        recovery = json.loads(z.read('recovery.json'))
        need(recovery['acceptance'] is False and recovery['verify_outcome'] == 'interrupted' and recovery['trial_files'] == 84 and recovery['check_verify_same_input'] is True and recovery['workspace_verdicts_changed'] is False, 'unexpected recovery state')
        need(z.read('identity.txt').decode().splitlines() == ['a59dfc02ecc7200e50f38201c5b05e77468c24ab','822f3419027c281d36796ef77dae7eebe8355071','f4332bf073b45ec8c9fda44ca98deff353cdb37f'], 'source identity mismatch')
        check = json.loads(z.read('trace/call-adje8woo/inputs.json'))
        verify = json.loads(z.read('trace/call-flsnhp_5/inputs.json'))
        expected = verify['input_sha256']
        need(check['input_sha256'] == expected and len(expected) == 84 and check['real_sha256'] == verify['real_sha256'] == REAL, 'verifier identity mismatch')
        need(verify['argv'] == ['verify','src/Behavior.lex.tex','--diagnostic-format','json'], 'unexpected argv')
        files = {}
        for name in z.namelist():
            if not name.startswith('trial/') or name.endswith('/'):
                continue
            p = PurePosixPath(name[6:])
            need(not p.is_absolute() and '..' not in p.parts and p.parts and p.as_posix() == name[6:], 'unsafe trial path')
            need(name[6:] in expected, 'unexpected trial member')
            data = z.read(name)
            need(hashlib.sha256(data).hexdigest() == expected[name[6:]], 'trial digest mismatch')
            files[name[6:]] = data
        need(set(files) == set(expected) and sum(map(len,files.values())) == recovery['trial_bytes'], 'incomplete trial')
        out.mkdir(parents=True, exist_ok=False)
        for name,data in files.items():
            dest = out / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)
        print('84/84 exact trial inputs verified; no proof verdict admitted')


if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('usage: recover-exact-trial.py ARCHIVE OUTPUT_DIRECTORY')
    recover(*map(Path,sys.argv[1:]))
