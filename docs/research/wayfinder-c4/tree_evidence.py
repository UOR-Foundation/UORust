"""Research only: compare two immutable Git commit trees in a trusted local object store.
No credential, network, checkout, publisher, or production authority. Python 3.10+.
"""
import hashlib
import json
import os
import re
import subprocess
import tempfile
from pathlib import Path

OID = re.compile(r"[0-9a-f]{40}")
PATH = re.compile(r"[A-Za-z0-9_./-]{1,240}")
MAX_TREE = 8 * 1024 * 1024
MAX_BLOB = 4 * 1024 * 1024
MAX_TOTAL = 16 * 1024 * 1024
MAX_CHANGES = 100


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def canonical(value):
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=True).encode("ascii")


def git(repo, *args):
    # Caller must provide a trusted, locally populated object database and Git binary.
    env = {"PATH": os.defpath, "HOME": "/nonexistent", "GIT_CONFIG_NOSYSTEM": "1",
           "GIT_CONFIG_GLOBAL": os.devnull, "GIT_NO_REPLACE_OBJECTS": "1",
           "GIT_NO_LAZY_FETCH": "1", "GIT_OPTIONAL_LOCKS": "0", "LC_ALL": "C"}
    result = subprocess.run(["git", "--no-replace-objects", "-C", str(repo), *args],
                            env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE, timeout=30)
    require(result.returncode == 0, "git read failed")
    return result.stdout


def inventory(repo, commit):
    require(isinstance(commit, str) and OID.fullmatch(commit), "invalid commit identity")
    require(git(repo, "cat-file", "-t", commit) == b"commit\n", "not a commit")
    raw = git(repo, "ls-tree", "-r", "-z", "--full-tree", commit)
    require(len(raw) <= MAX_TREE and (not raw or raw.endswith(b"\0")), "invalid tree inventory")
    result = {}
    for record in raw.split(b"\0")[:-1]:
        meta, name = record.split(b"\t", 1)
        mode, kind, oid = meta.decode("ascii").split(" ")
        path = name.decode("ascii")
        require(PATH.fullmatch(path) and all(x and x not in (".", "..") and x.lower() != ".git" for x in path.split("/")), "unsafe path")
        require(path not in result and OID.fullmatch(oid), "duplicate or invalid entry")
        require((mode, kind) in {("100644", "blob"), ("100755", "blob"), ("120000", "blob"), ("160000", "commit")}, "unsupported tree entry")
        result[path] = (mode, oid)
    return result


def blob(repo, oid):
    size = int(git(repo, "cat-file", "-s", oid))
    require(0 <= size <= MAX_BLOB, "blob size limit")
    data = git(repo, "cat-file", "blob", oid)
    require(len(data) == size, "blob size mismatch")
    # Independently bind raw bytes to the Git SHA-1 object identifier.
    require(hashlib.sha1(b"blob " + str(size).encode() + b"\0" + data).hexdigest() == oid, "object identity mismatch")
    return data


def evidence(repo, base, candidate, allowed):
    before, after = inventory(repo, base), inventory(repo, candidate)
    changed = sorted(p for p in before.keys() | after.keys() if before.get(p) != after.get(p))
    require(len(changed) <= MAX_CHANGES, "change count limit")
    rows, total = [], 0
    for p in changed:
        require(p in allowed, "unauthorized path: " + p)
        require(p in before and p in after, "addition or deletion: " + p)
        old_mode, old_oid = before[p]
        new_mode, new_oid = after[p]
        require(old_mode == new_mode == "100644", "non-regular or executable: " + p)
        old, new = blob(repo, old_oid), blob(repo, new_oid)
        total += len(old) + len(new)
        require(total <= MAX_TOTAL and old != new, "total size or unchanged bytes")
        rows.append({"path": p, "old": sha(old), "next": sha(new), "oldMode": old_mode,
                     "newMode": new_mode, "bytes": len(new)})
    return {"base": base, "candidate": candidate, "files": rows,
            "outputDigest": sha(canonical(rows)), "baseInventoryDigest": sha(canonical(before)),
            "candidateInventoryDigest": sha(canonical(after))}


def selftest():
    with tempfile.TemporaryDirectory() as temp:
        root = Path(temp)
        def run(*args):
            return subprocess.check_output(["git", "-C", temp, *args], stderr=subprocess.DEVNULL).decode().strip()
        run("init", "-q")
        run("config", "user.email", "fixture@example.invalid")
        run("config", "user.name", "fixture")
        run("config", "core.filemode", "true")
        (root / "frontier.toml").write_bytes(b"old\x00\xff\n")
        (root / "README.md").write_text("unchanged")
        run("add", "."); run("commit", "-qm", "base")
        base = run("rev-parse", "HEAD")
        allowed = {"frontier.toml"}
        count = 0
        def check(ok):
            nonlocal count
            require(ok, "test failed")
            count += 1
        def commit():
            run("add", "-A"); run("commit", "-qm", "candidate")
            return run("rev-parse", "HEAD")
        def refuse(head, reason, policy=allowed):
            try:
                evidence(root, base, head, policy)
            except ValueError as exc:
                check(reason in str(exc))
            else:
                raise AssertionError("accepted invalid candidate: " + reason)
        check(evidence(root, base, base, allowed)["files"] == [])
        (root / "frontier.toml").write_bytes(b"new\x00\xfe\n")
        good = commit()
        e = evidence(root, base, good, allowed)
        check(e["files"] == [{"path":"frontier.toml", "old":sha(b"old\x00\xff\n"), "next":sha(b"new\x00\xfe\n"), "oldMode":"100644", "newMode":"100644", "bytes":6}])
        check(e == evidence(root, base, good, allowed))
        check(e["outputDigest"] == sha(canonical(e["files"])))
        (root / "README.md").write_text("tampered")
        refuse(commit(), "unauthorized path")
        run("reset", "--hard", good)
        (root / "frontier.toml").chmod(0o755)
        refuse(commit(), "non-regular")
        run("reset", "--hard", good)
        (root / "frontier.toml").unlink()
        (root / "frontier.toml").symlink_to("README.md")
        refuse(commit(), "non-regular")
        run("reset", "--hard", good)
        (root / "frontier.toml").unlink()
        refuse(commit(), "addition or deletion")
        run("reset", "--hard", good)
        (root / "new.txt").write_text("new")
        refuse(commit(), "addition or deletion", allowed | {"new.txt"})
        run("reset", "--hard", good)
        (root / ".github/workflows").mkdir(parents=True)
        (root / ".github/workflows/new.yml").write_text("untrusted")
        refuse(commit(), "unauthorized path")
        run("reset", "--hard", good)
        (root / "frontier.toml").write_bytes(b"x" * (MAX_BLOB + 1))
        refuse(commit(), "blob size limit")
        run("reset", "--hard", good)
        (root / "bad\npath").write_text("invalid")
        refuse(commit(), "unsafe path")
        for bad in ("HEAD", "--help", "0" * 40):
            try:
                evidence(root, base, bad, allowed)
            except ValueError:
                check(True)
            else:
                raise AssertionError("invalid commit accepted")
        return count


if __name__ == "__main__":
    print(f"{selftest()} real Git fixture controls passed")
