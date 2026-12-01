"""Research-only ZIP payload validation. No extraction, network or writes.
Expected paths, sizes and hashes must come from independently derived evidence.
"""
import hashlib
import io
import re
import stat
import warnings
import zipfile

MAX_ARCHIVE = 8 * 1024 * 1024
MAX_FILE = 4 * 1024 * 1024
MAX_TOTAL = 16 * 1024 * 1024
MAX_FILES = 100
HEX = re.compile(r"[0-9a-f]{64}")
PATH = re.compile(r"[A-Za-z0-9_./-]{1,240}")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def safe_path(path):
    return isinstance(path, str) and PATH.fullmatch(path) and all(
        part not in ("", ".", "..") and part.lower() != ".git"
        for part in path.split("/")
    )


def sha(data):
    return hashlib.sha256(data).hexdigest()


def verify_archive(data, archive_digest, archive_size, expected):
    require(type(data) is bytes and type(archive_size) is int
            and len(data) == archive_size and 0 < archive_size <= MAX_ARCHIVE,
            "archive size")
    require(isinstance(archive_digest, str) and archive_digest == "sha256:" + sha(data),
            "archive digest")
    require(type(expected) is dict and 0 < len(expected) <= MAX_FILES, "expected inventory")
    folded = set()
    total = 0
    for path, entry in expected.items():
        require(safe_path(path) and path.lower() not in folded, "unsafe expected path")
        folded.add(path.lower())
        require(type(entry) is dict and set(entry) == {"sha256", "size"}
                and isinstance(entry["sha256"], str) and HEX.fullmatch(entry["sha256"])
                and type(entry["size"]) is int and 0 <= entry["size"] <= MAX_FILE,
                "expected file identity")
        total += entry["size"]
    require(total <= MAX_TOTAL, "expected total")
    actual = {}
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            infos = archive.infolist()
            require(len(infos) == len(expected), "archive inventory count")
            for info in infos:
                path = info.filename
                require(info.orig_filename == path and safe_path(path)
                        and path in expected and path not in actual, "archive path or duplicate")
                mode = info.external_attr >> 16
                require(not info.is_dir() and not (info.external_attr & 0x10)
                        and stat.S_IFMT(mode) in (0, stat.S_IFREG)
                        and not (mode & 0o7111), "archive file mode")
                require(not (info.flag_bits & 1) and info.compress_type in
                        (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED), "archive encoding")
                entry = expected[path]
                require(info.file_size == entry["size"], "file size metadata")
                with archive.open(info) as stream:
                    payload = stream.read(entry["size"] + 1)
                    require(len(payload) == entry["size"] and not stream.read(1), "file size")
                require(sha(payload) == entry["sha256"], "file digest")
                actual[path] = {"sha256": sha(payload), "size": len(payload)}
    except (zipfile.BadZipFile, RuntimeError, NotImplementedError, EOFError, OSError) as exc:
        raise ValueError("invalid archive") from exc
    require(actual == expected, "incomplete payload")
    return {"state": "PAYLOAD_BYTES_MATCH_EXPECTED", "files": actual, "write": False}


def selftest():
    def build(rows):
        buf = io.BytesIO()
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", UserWarning)
            with zipfile.ZipFile(buf, "w", compression=zipfile.ZIP_DEFLATED) as archive:
                for name, value, mode in rows:
                    info = zipfile.ZipInfo(name)
                    info.create_system = 3
                    info.external_attr = mode << 16
                    info.compress_type = zipfile.ZIP_DEFLATED
                    archive.writestr(info, value)
        return buf.getvalue()
    path = "frontier.toml"
    value = b"new\x00\xff\n"
    mode = stat.S_IFREG | 0o644
    expected = {path: {"sha256": sha(value), "size": len(value)}}
    good = build([(path, value, mode)])
    n = 0

    def test(data, policy=expected, digest=None, size=None, accept=False):
        nonlocal n
        try:
            result = verify_archive(data, digest if digest is not None else "sha256:" + sha(data),
                                    len(data) if size is None else size, policy)
        except ValueError:
            require(not accept, "valid fixture refused")
        else:
            require(accept and result["write"] is False, "invalid fixture accepted")
        n += 1

    test(good, accept=True)
    test(good, digest="sha256:" + "0" * 64)
    test(good, size=len(good) + 1)
    test(good[:-10])
    test(b"not a zip")
    test(build([(path, b"bad\x00\xff\n", mode)]))
    test(build([(path, value + b"x", mode)]))
    test(build([]))
    test(build([(path, value, mode), (path, value, mode)]))
    test(build([(path, value, mode), ("README.md", b"extra", mode)]))
    test(build([("../frontier.toml", value, mode)]))
    test(build([("/frontier.toml", value, mode)]))
    test(build([(".github/workflows/core.yml", value, mode)]))
    test(build([(path, value, stat.S_IFLNK | 0o777)]))
    test(build([(path, value, stat.S_IFREG | 0o755)]))
    test(build([(path, value, stat.S_IFDIR | 0o644)]))
    test(good, policy={path: {"sha256": sha(value), "size": MAX_FILE + 1}})
    test(good, policy={"../frontier.toml": expected[path]})
    test(good, policy={path: expected[path], path.upper(): expected[path]})
    test(good, policy={path: {"sha256": sha(value), "size": True}})
    test(b"x" * (MAX_ARCHIVE + 1))
    return n


if __name__ == "__main__":
    print(f"{selftest()} real ZIP fixture controls passed")
