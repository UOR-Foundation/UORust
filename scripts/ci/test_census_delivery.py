#!/usr/bin/env python3
"""Real Git integration of the two delivery scripts; no SDK/network/remote writes."""
import json, os, pathlib, subprocess, tempfile, unittest
HERE=pathlib.Path(__file__).resolve().parent
PUSH=HERE/'push.sh'; LAND=HERE/'land-register.sh'
def git(cwd,*args,env):
    return subprocess.check_output(['git',*args],cwd=cwd,env=env,stderr=subprocess.STDOUT,text=True).strip()
def write(path,text):
    path.parent.mkdir(parents=True,exist_ok=True);path.write_text(text)
    if path.suffix=='.sh' or path.name=='gh':path.chmod(0o755)
def case(label,move=False,key_move=False,sdk_exit=0,deadline='9999999999',plant=False,missing_main=False,ledger_exit=0):
    with tempfile.TemporaryDirectory(prefix='uor22-') as tmp:
        w=pathlib.Path(tmp); origin=w/'origin.git';repo=w/'repo';other=w/'other';bin_dir=w/'bin';bin_dir.mkdir()
        env=dict(HOME=str(w),LC_ALL='C',GIT_CONFIG_NOSYSTEM='1',GIT_CONFIG_GLOBAL=str(w/'gitconfig'),GIT_AUTHOR_NAME='fixture',GIT_AUTHOR_EMAIL='fixture@example.invalid',GIT_COMMITTER_NAME='fixture',GIT_COMMITTER_EMAIL='fixture@example.invalid',GITHUB_REPOSITORY='example/repo',GH_TOKEN='fixture-only',GITHUB_RUN_ID='77',GITHUB_RUN_ATTEMPT='1',GITHUB_STEP_SUMMARY=str(w/'summary'),GH_LOG=str(w/'gh.log'),SDK_LOG=str(w/'sdk.log'),LEDGER_LOG=str(w/'ledger.log'),SDK_EXIT=str(sdk_exit),LEDGER_EXIT=str(ledger_exit),REBASE='1',INPUTS='notes key',PATH=str(bin_dir)+':'+os.environ['PATH'],GIT_ALLOW_PROTOCOL='file')
        for k in ('GIT_DIR','GIT_WORK_TREE','GIT_INDEX_FILE','GIT_PREFIX','MOVED_EXIT'):env.pop(k,None)
        git(w,'config','--file',str(w/'gitconfig'),'init.defaultBranch','main',env=env)
        git(w,'config','--file',str(w/'gitconfig'),f'url.{origin.as_uri()}.insteadOf','https://github.com/example/repo.git',env=env)
        git(w,'init','--bare',str(origin),env=env);git(w,'init',str(repo),env=env)
        write(bin_dir/'gh','#!/bin/bash\nprintf "%s\\n" "$*" >>"$GH_LOG"\n')
        push=PUSH.read_text()
        if plant:
            # restore pre-fix early return for every no-op
            assert push.count('if [[ -z ${MOVED_EXIT:-} ]]; then')==1
            push=push.replace('if [[ -z ${MOVED_EXIT:-} ]]; then','if true; then')
        write(repo/'scripts/ci/push.sh',push);write(repo/'scripts/ci/land-register.sh',LAND.read_text())
        write(repo/'scripts/ci/sdk.sh','''#!/bin/bash
set -euo pipefail
printf '%s\\n' "$(git rev-parse HEAD)" >>"$SDK_LOG"
# The measured snapshot must still be the old register.
grep -Fxq 'sample = "old"' target/measured/a.toml
printf 'sample = "fresh"\\n' >crates/uorust/demo/a.toml
exit "$SDK_EXIT"
''')
        write(repo/'scripts/mir/ledger.py','''import os,sys,pathlib
if sys.argv[1]=='mir-key': print(pathlib.Path('key').read_text().strip())
elif sys.argv[1]=='record':
    with open(os.environ['LEDGER_LOG'],'a') as f:f.write('record\\n')
    pathlib.Path('crates/uorust/ledger/record').write_text('fresh\\n')
    raise SystemExit(int(os.environ['LEDGER_EXIT']))
else: raise SystemExit(2)
''')
        write(repo/'key','0123456789abcdef-fedcba9876543210\n');write(repo/'notes','old\n');write(repo/'rust-toolchain.toml','channel = "1.97.1"\n');write(repo/'crates/uorust/demo/a.toml','sample = "old"\n');write(repo/'crates/uorust/ledger/record','old\n')
        git(repo,'add','-A',env=env);git(repo,'commit','-m','base',env=env);git(repo,'push',str(origin),'HEAD:main',env=env)
        measured=git(repo,'rev-parse','HEAD',env=env);base=measured
        if move:
            git(w,'clone',str(origin),str(other),env=env)
            write(other/'notes','new input\n')
            if key_move:write(other/'key','0123456789abcdef-0000000000000000\n')
            git(other,'add','-A',env=env);git(other,'commit','-m','moved',env=env);git(other,'push','origin','HEAD:main',env=env);base=git(other,'rev-parse','HEAD',env=env)
        if missing_main:git(origin,'update-ref','-d','refs/heads/main',env=env)
        run=subprocess.run(['bash','scripts/ci/land-register.sh','demo',deadline],cwd=repo,env=env,text=True,capture_output=True,timeout=30)
        notices=[json.loads(l.split('::notice title=uor-delivery-outcome::',1)[1]) for l in run.stderr.splitlines() if l.startswith('::notice title=uor-delivery-outcome::')]
        assert len(notices)==1,(label,run.returncode,run.stdout,run.stderr)
        n=notices[0];sdk=(w/'sdk.log').read_text().splitlines() if (w/'sdk.log').exists() else [];ledger=(w/'ledger.log').read_text().splitlines() if (w/'ledger.log').exists() else [];dispatch=(w/'gh.log').read_text().splitlines() if (w/'gh.log').exists() else []
        actual=git(origin,'rev-parse','main',env=env) if not missing_main else None
        if missing_main: expected=(4,'REFUSED',0,0,0)
        elif not move:expected=(0,'NO_CHANGE',0,0,0)
        elif deadline=='0':expected=(0,'DEFERRED_DEADLINE',0,0,0)
        elif key_move:expected=(0,'DEFERRED_STALE_KEY',0,0,0)
        elif sdk_exit:expected=(sdk_exit,'FAILED',1,0,0)
        elif ledger_exit:expected=(ledger_exit,'FAILED',1,1,0)
        else:expected=(0,'LANDED',1,1,1)
        observed=(run.returncode,n['outcome'],len(sdk),len(ledger),len(dispatch))
        if plant:
            assert observed!=expected and observed==(0,'NO_CHANGE',0,0,0),(label,observed,expected)
        else:assert observed==expected,(label,observed,expected,run.stdout,run.stderr)
        if expected[1]=='LANDED' and not plant:
            assert actual!=base and git(origin,'rev-parse','main^',env=env)==base and sdk==[base]
            assert git(origin,'show','main:crates/uorust/demo/a.toml',env=env)=='sample = "fresh"'
            assert dispatch==['workflow run generate.yml --repo example/repo --ref main']
            assert n['remote']==actual and n['base']==base
        elif not missing_main:
            assert actual==base and git(origin,'show','main:crates/uorust/demo/a.toml',env=env)=='sample = "old"'
        if expected[1] in ('FAILED','DEFERRED_STALE_KEY') and not plant: assert n['measured']==measured and n['head']==base
        if ledger_exit:
            assert actual==base and sdk==[base]
            assert git(origin,'show','main:crates/uorust/ledger/record',env=env)=='old'
            assert (repo/'crates/uorust/ledger/record').read_text()=='fresh\n'
            assert (repo/'crates/uorust/demo/a.toml').read_text()=='sample = "fresh"\n'
            assert f'refreshed ledger record on {base} failed with exit {ledger_exit}' in run.stderr
            assert (w/'summary').read_text().splitlines()==['delivery outcome (producer claim): FAILED']
        print(label, 'PASS', observed, flush=True)
class CensusDelivery(unittest.TestCase):
    def test_fresh_noop(self):
        case("fresh no-op")

    def test_moving_main(self):
        case("moving-main refresh", move=True)

    def test_key_moved(self):
        case("key moved", move=True, key_move=True)

    def test_child_failure(self):
        case("child failure", move=True, sdk_exit=42)

    def test_child_timeout(self):
        case("child timeout", move=True, sdk_exit=124)

    def test_ledger_record_failure(self):
        # A partial local record is not rolled back, but must never reach main.
        case("ledger record failure", move=True, ledger_exit=43)

    def test_expired_deadline(self):
        case("deadline", move=True, deadline="0")

    def test_missing_main(self):
        case("missing main", missing_main=True)

    def test_planted_early_return(self):
        case("planted early return", move=True, plant=True)


if __name__ == "__main__":
    unittest.main()
