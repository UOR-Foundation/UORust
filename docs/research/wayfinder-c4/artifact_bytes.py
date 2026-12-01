"""Research-only ZIP payload validation. No extraction, network or writes.
Expected paths, sizes and hashes must come from independently derived evidence.

Supported ZIP profile (narrow; anything else is refused, not repaired):
- byte 0 is the first local file header; entries are contiguous; the central
  directory starts immediately after the last entry's data; the 22-byte end
  record (EOCD) follows the central directory immediately and ends at EOF.
  No prefix, suffix, gap, archive comment, embedded or concatenated archive.
- each local header and its central record agree exactly (version needed,
  flags, method, time, date, CRC-32, sizes, name) and the central offset is
  the actual local header offset, in the same order. Single disk only.
- general purpose flags 0 (no data descriptor, encryption or UTF-8 name flag),
  version needed <= 20, method stored or deflate, no extra fields, no file
  comments, internal attributes 0, no ZIP64 sentinel values.
Real provider artifact ZIPs may use data descriptors, ZIP64 or extra fields;
that format is NOT measured here, so those profiles are refused until it is.
Magic numbers inside payload bytes are legitimate: the walk skips each payload
by its declared size and never searches for signatures.
"""
import hashlib
import io
import re
import stat
import struct
import warnings
import zipfile
import zlib

MAX_ARCHIVE = 8 * 1024 * 1024
MAX_FILE = 4 * 1024 * 1024
MAX_TOTAL = 16 * 1024 * 1024
MAX_FILES = 100
HEX = re.compile(r"[0-9a-f]{64}")
PATH = re.compile(r"[A-Za-z0-9_./-]{1,240}")
LFH, CDH, EOCD = b"PK\x03\x04", b"PK\x01\x02", b"PK\x05\x06"
FIELDS = ("version", "flags", "method", "time", "date", "crc", "csize", "usize", "name")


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


def walk(data):
    """Account for every byte from 0 to EOF under the supported profile."""
    n, pos, local, central = len(data), 0, [], []
    while data[pos:pos + 4] == LFH:
        require(pos + 30 <= n and len(local) < MAX_FILES, "truncated local header or file count")
        v = struct.unpack_from("<4xHHHHHIIIHH", data, pos)
        start = pos + 30 + v[8]
        row = dict(zip(FIELDS, v[:8] + (data[pos + 30:start],)), offset=pos, start=start)
        require(v[9] == 0, "unsupported profile: extra field")
        require(row["flags"] == 0, "unsupported profile: flags or data descriptor")
        require(row["version"] <= 20 and row["method"] in (0, 8), "unsupported profile: version or method")
        require(0xFFFFFFFF not in (row["csize"], row["usize"]), "unsupported profile: zip64")
        pos = start + row["csize"]
        require(start <= n and pos <= n, "truncated entry")
        local.append(row)
    cd = pos
    while data[pos:pos + 4] == CDH:
        require(pos + 46 <= n and len(central) < len(local), "truncated or extra central record")
        v = struct.unpack_from("<4xHHHHHHIIIHHHHHII", data, pos)
        end = pos + 46 + v[9]
        require(end <= n, "truncated central record")
        require(v[10] == v[11] == v[12] == v[13] == 0, "unsupported profile: central extra, comment, disk or attributes")
        central.append(dict(zip(FIELDS, v[1:9] + (data[pos + 46:end],)), made=v[0], external=v[14], offset=v[15]))
        pos = end
    require(data[pos:pos + 4] == EOCD, "unaccounted prefix, gap or embedded data")
    require(pos + 22 == n, "truncated end record or unaccounted suffix")
    disk, cd_disk, here, total, size, offset, comment = struct.unpack_from("<4xHHHHIIH", data, pos)
    require(disk == cd_disk == comment == 0 and here == total == len(central) == len(local)
            and size == pos - cd and offset == cd and 0xFFFF not in (here, total)
            and 0xFFFFFFFF not in (size, offset), "end record does not account for the archive")
    for a, b in zip(local, central):
        require(all(a[k] == b[k] for k in FIELDS) and a["offset"] == b["offset"],
                "local and central records disagree or overlap")
    return local, central


def inflate(data, row):
    raw = data[row["start"]:row["start"] + row["csize"]]
    if row["method"] == 0:
        require(row["csize"] == row["usize"], "stored size")
        return raw
    d = zlib.decompressobj(-15)
    try:
        out = d.decompress(raw, row["usize"] + 1)  # bounded: never more than declared + 1
    except zlib.error as exc:
        raise ValueError("invalid deflate stream") from exc
    require(len(out) == row["usize"] and d.eof and not d.unconsumed_tail and not d.unused_data,
            "bounded decompression size or trailing data")
    return out


def verify_archive(data, archive_digest, archive_size, expected):
    require(type(data) is bytes and type(archive_size) is int
            and len(data) == archive_size and 0 < archive_size <= MAX_ARCHIVE,
            "archive size")
    require(isinstance(archive_digest, str) and archive_digest == "sha256:" + sha(data),
            "archive digest")
    # Empty expected inventory means an empty payload: only a bare 22-byte EOCD matches.
    require(type(expected) is dict and 0 <= len(expected) <= MAX_FILES, "expected inventory")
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
    local, central = walk(data)
    require(len(local) == len(expected), "archive inventory count")
    actual = {}
    for row, c in zip(local, central):
        try:
            path = row["name"].decode("ascii")
        except UnicodeDecodeError as exc:
            raise ValueError("archive path") from exc
        require(safe_path(path) and path in expected and path not in actual, "archive path or duplicate")
        mode = c["external"] >> 16
        require(c["made"] >> 8 in (0, 3) and not (c["external"] & 0x10) and not path.endswith("/")
                and stat.S_IFMT(mode) in (0, stat.S_IFREG) and not (mode & 0o7111), "archive file mode")
        entry = expected[path]
        require(row["usize"] == entry["size"], "file size metadata")
        payload = inflate(data, row)
        require(zlib.crc32(payload) == row["crc"], "crc")
        require(sha(payload) == entry["sha256"], "file digest")
        actual[path] = {"sha256": sha(payload), "size": len(payload)}
    # Second, independent view: the stdlib reader must see the same entries at the same offsets.
    try:
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            infos = archive.infolist()
            require([(i.filename, i.header_offset) for i in infos]
                    == [(r["name"].decode("ascii"), r["offset"]) for r in local], "reader views disagree")
            for info in infos:
                require(sha(archive.read(info)) == actual[info.filename]["sha256"], "reader views disagree")
    except (zipfile.BadZipFile, RuntimeError, NotImplementedError, EOFError, OSError) as exc:
        raise ValueError("invalid archive") from exc
    require(actual == expected, "incomplete payload")
    return {"state": "PAYLOAD_BYTES_MATCH_EXPECTED", "files": actual, "write": False}


def selftest():
    def build(rows, comment=b"", compression=zipfile.ZIP_DEFLATED, extra=b"", zip64=False):
        buf = io.BytesIO()
        with warnings.catch_warnings():
            warnings.simplefilter("ignore", UserWarning)
            with zipfile.ZipFile(buf, "w", compression=compression) as archive:
                for name, value, mode in rows:
                    info = zipfile.ZipInfo(name)
                    info.create_system = 3
                    info.external_attr = mode << 16
                    info.compress_type = compression
                    info.extra = extra
                    with archive.open(info, "w", force_zip64=zip64) as out:
                        out.write(value)
                archive.comment = comment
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
    # --- A1 structural-coverage controls (added) ---
    G, E = b"payload-good", b"payload-evil"
    pol = {path: {"sha256": sha(G), "size": len(G)}}
    gz, ez = build([(path, G, mode)]), build([(path, E, mode)])
    checks = []

    def ctl(name, data, policy=pol, accept=False):
        test(data, policy, accept=accept)
        checks.append(name)

    def patch(data, offset, fmt, value):
        out = bytearray(data)
        struct.pack_into(fmt, out, offset, value)
        return bytes(out)

    def cd_offset(data):
        return struct.unpack_from("<I", data, len(data) - 6)[0]
    ctl("positive good profile", gz, accept=True)
    # Defect 1: Python zipfile alone resolves the embedded (good) directory here.
    outer = build([(path, E, mode)], comment=gz)
    with zipfile.ZipFile(io.BytesIO(outer)) as z:
        require(z.read(path) == G, "fixture no longer demonstrates the parser differential")
    ctl("evil archive with good archive embedded in EOCD comment", outer)
    ctl("good archive with good archive embedded in EOCD comment", build([(path, G, mode)], comment=gz))
    ctl("plain EOCD comment", build([(path, G, mode)], comment=b"note"))
    ctl("evil zip + good zip concatenated", ez + gz)
    ctl("good zip + evil zip concatenated", gz + ez)
    ctl("1 KiB prefix before good zip", b"\x00" * 1024 + gz)
    ctl("1 trailing byte after good zip", gz + b"\x00")
    two = build([(path, G, mode), ("lift-verdicts.toml", b"v", mode)])
    pol2 = {**pol, "lift-verdicts.toml": {"sha256": sha(b"v"), "size": 1}}
    ctl("positive two-entry profile", two, pol2, accept=True)
    ctl("overlap: second central offset points at first entry", patch(two, cd_offset(two) + 46 + len(path) + 42, "<I", 0), pol2)
    ctl("local name differs from central name", patch(gz, 30 + len(path) - 1, "<B", ord("x")))
    ctl("local CRC differs from central CRC", patch(gz, 14, "<I", 0))
    ctl("local method differs from central", patch(gz, 8, "<H", 0))
    c = cd_offset(gz)
    gap = gz[:c] + b"\x00" * 16 + gz[c:]
    ctl("gap before central directory (offsets fixed up)", patch(gap, len(gap) - 6, "<I", c + 16))
    ctl("EOCD entry count disagrees", patch(gz, len(gz) - 12, "<H", 2))
    ctl("truncated by one byte", gz[:-1])
    ctl("truncated inside local header", gz[:20])
    stored_sig = b"x" + LFH + b"y" + CDH + b"z" + EOCD + b"\x00" * 18
    ctl("legitimate signatures inside stored payload",
        build([(path, stored_sig, mode)], compression=zipfile.ZIP_STORED),
        {path: {"sha256": sha(stored_sig), "size": len(stored_sig)}}, accept=True)
    noise = b"".join(hashlib.sha256(bytes([i])).digest() for i in range(64)) + LFH + CDH + EOCD
    deflated = build([(path, noise, mode)])
    require(EOCD in deflated[30 + len(path):cd_offset(deflated)], "deflate fixture lacks embedded signature")
    ctl("legitimate signatures inside deflated payload", deflated,
        {path: {"sha256": sha(noise), "size": len(noise)}}, accept=True)
    ctl("data descriptor flag (local and central agree)", patch(patch(gz, 6, "<H", 8), c + 8, "<H", 8))
    ctl("extra field profile", build([(path, G, mode)], extra=b"\xfe\xca\x00\x00"))
    ctl("zip64 profile", build([(path, G, mode)], zip64=True))
    ctl("CRC wrong in both records", patch(patch(gz, 14, "<I", 1), c + 16, "<I", 1))
    big = b"A" * 4096
    bomb = build([(path, big, mode)])
    cb = cd_offset(bomb)
    ctl("declared size smaller than inflated stream", patch(patch(bomb, 22, "<I", 10), cb + 24, "<I", 10),
        {path: {"sha256": sha(big[:10]), "size": 10}})
    empty = build([])
    require(len(empty) == 22, "empty fixture is not a bare EOCD")
    ctl("empty payload: bare EOCD with empty inventory", empty, {}, accept=True)
    ctl("non-empty archive with empty inventory", gz, {})
    ctl("empty archive with comment and empty inventory", build([], comment=b"x"), {})
    return n, checks


if __name__ == "__main__":
    import sys
    sys.dont_write_bytecode = True
    count, names = selftest()
    for name in names:
        print("PASS " + name)
    print(f"{count} real ZIP fixture controls passed")
