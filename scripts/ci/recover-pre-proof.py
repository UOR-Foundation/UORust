"""Recover only the exact pre-proof tree from a failed writer receipt."""
import hashlib
import sys
import zipfile
from pathlib import Path

ARCHIVE = '16a99c7216799ccebdd56b447369b4ca81fa503041dfb40fd27797cf23f178dc'
PATCH = '666fcb9cf6e393bd8bddbe68c91a8a67389b59bc2662d4eb795116820ebcdb3b'
TREE = '4a4c87f185267752619fe35752c6f5a24944a16c'
SOURCE = 'a59dfc02ecc7200e50f38201c5b05e77468c24ab'
SOURCE_TREE = '822f3419027c281d36796ef77dae7eebe8355071'
BASE = 'f4332bf073b45ec8c9fda44ca98deff353cdb37f'
REGISTER = '9c4c2d2ad1393aee1568a6de902b4b23173c816ae88dc5b260c4b4589dab639b'

def recover(archive, out):
    def need(condition, reason):
        if not condition:
            raise ValueError(reason)
    def digest(data):
        return hashlib.sha256(data).hexdigest()
    need(digest(archive.read_bytes()) == ARCHIVE, 'archive checksum mismatch')
    with zipfile.ZipFile(archive) as z:
        need(len(z.namelist()) == len(set(z.namelist())), 'duplicate archive member')
        need(z.read('identity.txt').decode().splitlines() == [SOURCE,SOURCE_TREE,BASE], 'source identity mismatch')
        need(z.read('outcomes.txt').decode().splitlines() == ['format=success','generate=failure','acceptance=false'], 'unexpected outcome')
        need(z.read('generated-tree.txt').decode().strip() == TREE, 'tree mismatch')
        patch = z.read('generated.patch')
        need(digest(patch) == PATCH, 'patch checksum mismatch')
        need(digest(z.read('registers/lift-verdicts.toml')) == REGISTER, 'workspace verdict mismatch')
        log = z.read('generate.log').decode()
        need('proved 3, refused 1 in 3 verifier runs' in log, 'fixture checkpoint missing')
        need('dumped the MIR of . into target/mir' in log, 'workspace capture checkpoint missing')
        need(' -- prove . --out target/uorust-prove ' in log, 'workspace proof checkpoint missing')
        paths = z.read('generated-paths.txt').decode().splitlines()
        allowed = {'.github/workflows/core.yml','.github/workflows/crates.yml','.github/workflows/release-bump.yml','.github/workflows/std.yml','README.md','app/src/Features.lex.tex','app/src/Guide.lex.tex','app/src/Quality.lex.tex','app/src/Release.lex.tex','app/src/Security.lex.tex','app/src/System.lex.tex','crates/uorust/src/lex.rs','crates/uorust/src/lex/hygiene.rs','crates/uorust/tests/engine.rs','crates/uorust/tests/fixtures/mir-path/lift-verdicts.toml'}
        need(len(paths) == 90, 'path count mismatch')
        for line in paths:
            for p in line.split('\t')[1:]:
                need(p in allowed or p.startswith('crates/uorust/tests/fixtures/thermostat-prism/'), 'unexpected patch path '+p)
        out.write_bytes(patch)
    print('verified failed-run archive, 90 change records, exact pre-proof patch; no proof admission')

if __name__ == '__main__':
    if len(sys.argv) != 3:
        raise SystemExit('usage: recover.py ARCHIVE OUTPUT_PATCH')
    recover(*map(Path,sys.argv[1:]))
