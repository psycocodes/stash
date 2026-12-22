#!/usr/bin/env python3
"""local.py OUT.jsonl RUNS NAME=BINARY [NAME=BINARY ...] [--cases a,b] [--latency-ms 20] [--mb-s 0]

Compare builds of the `download` CLI against a server on this machine, so the network plays no part.
Builds alternate within each round. Every run checks the saved bytes, and records wall time, CPU time,
peak memory (VmHWM), requests, connections and the time from process start to the first media byte.
`--mb-s` caps what the server sends in all, like a home line; 0 leaves the disk and CPU as the limit.
The child gets an empty PATH: no ffmpeg or ffprobe runs, so all numbers are the engine's own.
"""
import argparse, hashlib, http.server, json, os, shutil, socketserver, statistics, subprocess, tempfile, threading, time

MB = 1 << 20
NOISE = os.urandom(MB)
BLOCK = memoryview(NOISE * 17)


def body(name, size):
    """Bytes of file `name`: a window into the noise, so files differ and cost no memory."""
    return BLOCK[int(hashlib.md5(name.encode()).hexdigest(), 16) % MB:], size


def segments(case):
    # hls: like DW's 1080p, small segments first and 10 MB ones later. dash: many small ones, latency-bound.
    return {"hls": [2 * MB] * 8 + [10 * MB] * 24, "dash": [200_000] * 300}[case]


CASES = {
    "direct": (["/direct/file.bin"], 200 * MB),
    "small": (["/small/file.bin"], 3 * MB),
    "hls": (["/hls/index.m3u8"], sum(segments("hls"))),
    "dash": (["/dash/index.mpd"], sum(segments("dash"))),
    "playlist": (["/list/feed.xml", "--jobs", "4"], 20 * 6 * MB),
}


class Server(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    request_queue_size = 128
    latency = 0.0
    rate = 0  # bytes a second over all connections; 0 = no cap

    def handle_error(self, *_):
        pass  # the client drops idle connections when it exits

    def pace(self, n):
        """Wait until the line has carried `n` more bytes."""
        with self.lock:
            self.free = max(self.free, time.monotonic()) + n / self.rate
            wait = self.free - time.monotonic()
        time.sleep(max(0, wait))

    def reset(self):
        self.lock, self.requests, self.connections, self.first = threading.Lock(), 0, 0, None
        self.free = 0.0


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"
    disable_nagle_algorithm = True

    def setup(self):
        super().setup()
        with self.server.lock:
            self.server.connections += 1
        time.sleep(self.server.latency)  # the TCP handshake's round trip

    def log_message(self, *_):
        pass

    def text(self, kind, s):
        s = s.encode()
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(s)))
        self.end_headers()
        self.wfile.write(s)

    def do_GET(self):
        with self.server.lock:
            self.server.requests += 1
        time.sleep(self.server.latency)
        case, _, name = self.path.strip("/").partition("/")
        if name == "index.m3u8":
            segs = "".join(f"#EXTINF:10,\n{i}.ts\n" for i in range(len(segments("hls"))))
            return self.text("application/vnd.apple.mpegurl", f"#EXTM3U\n#EXT-X-TARGETDURATION:10\n#EXT-X-PLAYLIST-TYPE:VOD\n{segs}#EXT-X-ENDLIST\n")
        if name == "index.mpd":
            n = len(segments("dash"))
            return self.text("application/dash+xml", f'<MPD type="static" mediaPresentationDuration="PT{n * 2}S"><Period><AdaptationSet mimeType="audio/mp4"><Representation id="a" bandwidth="1" codecs="mp4a.40.2"><SegmentTemplate media="$Number$.m4s" startNumber="0" duration="2" timescale="1"/></Representation></AdaptationSet></Period></MPD>')
        if name == "feed.xml":
            items = "".join(f'<item><title>Item {i}</title><enclosure url="{i}.bin" type="x/y"/></item>' for i in range(20))
            return self.text("application/rss+xml", f"<rss><channel><title>List</title>{items}</channel></rss>")
        size = {"direct": 200 * MB, "small": 3 * MB, "list": 6 * MB}.get(case) or segments(case)[int(name.split(".")[0])]
        start, end, status = 0, size - 1, 200
        if r := self.headers.get("Range"):
            a, b = r.removeprefix("bytes=").split("-")
            start, end, status = int(a), min(int(b or size - 1), size - 1), 206
        self.send_response(status)
        self.send_header("Content-Type", "application/octet-stream")
        self.send_header("Content-Length", str(end - start + 1))
        self.send_header("ETag", f'"{case}-{name}"')
        if status == 206:
            self.send_header("Content-Range", f"bytes {start}-{end}/{size}")
        self.end_headers()
        if self.server.first is None:
            self.server.first = time.monotonic()
        data, _ = body(self.path, size)
        try:
            at = start
            while at <= end:
                n = min(16 * MB, end + 1 - at) if not self.server.rate else min(MB // 4, end + 1 - at)
                if self.server.rate:
                    self.server.pace(n)
                self.connection.sendall(data[at % MB:at % MB + n])
                at += n
        except OSError:
            self.close_connection = True


def expected(case):
    """Hashes of the files the case must leave."""
    def one(paths):
        h = hashlib.sha256()
        for path, size in paths:
            data, _ = body(path, size)
            for at in range(0, size, MB):
                h.update(data[:min(MB, size - at)])
        return h.hexdigest()
    if case in ("hls", "dash"):
        ext = "ts" if case == "hls" else "m4s"
        return [one([(f"/{case}/{i}.{ext}", n) for i, n in enumerate(segments(case))])]
    if case == "playlist":
        return sorted(one([(f"/list/{i}.bin", 6 * MB)]) for i in range(20))
    return [one([(CASES[case][0][0], CASES[case][1])])]


def run(server, binary, args, tmp):
    server.reset()
    out, base = os.path.join(tmp, "out"), f"http://127.0.0.1:{server.server_address[1]}"
    cmd = [binary, "--no-ffmpeg", "--data", os.path.join(tmp, "data"), "--out", out, base + args[0], *args[1:]]
    start = time.monotonic()
    p = subprocess.Popen(cmd, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, env={"PATH": "/nonexistent", "HOME": tmp, **{k: v for k, v in os.environ.items() if k.startswith(("MALLOC_", "GLIBC_"))}})
    peak = 0
    while True:
        try:
            with open(f"/proc/{p.pid}/status") as f:
                peak = max([peak] + [int(l.split()[1]) for l in f if l.startswith("VmHWM:")])
        except OSError:
            pass
        pid, status, usage = os.wait4(p.pid, os.WNOHANG)
        if pid:
            break
        time.sleep(0.01)
    wall = time.monotonic() - start
    files = [os.path.join(d, f) for d, _, names in os.walk(out) for f in names]
    hashes = []
    for f in files:
        with open(f, "rb") as fh:
            hashes.append(hashlib.file_digest(fh, "sha256").hexdigest())
    return {
        "ok": status == 0, "hashes": sorted(hashes), "wall": round(wall, 3), "cpu": round(usage.ru_utime + usage.ru_stime, 3),
        "rss_mb": round(peak / 1024, 1), "requests": server.requests, "connections": server.connections,
        "first_byte": round((server.first or start) - start, 3), "err": p.stderr.read().decode()[-200:] if status else "",
    }


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("out"), ap.add_argument("runs", type=int), ap.add_argument("builds", nargs="+")
    ap.add_argument("--cases", default=",".join(CASES)), ap.add_argument("--latency-ms", type=float, default=20), ap.add_argument("--mb-s", type=float, default=0)
    a = ap.parse_args()
    server = Server(("127.0.0.1", 0), Handler)
    server.latency, server.rate = a.latency_ms / 1000, a.mb_s * MB
    server.reset()
    threading.Thread(target=server.serve_forever, daemon=True).start()
    builds, rows = [b.split("=", 1) for b in a.builds], []
    for case in a.cases.split(","):
        want = expected(case)
        for r in range(a.runs):
            for name, binary in builds if r % 2 == 0 else builds[::-1]:
                tmp = tempfile.mkdtemp(prefix="local-", dir=os.environ.get("BENCH_TMP"))
                row = run(server, binary, CASES[case][0], tmp)
                row["ok"] &= row.pop("hashes") == want
                rows.append({"case": case, "build": name, "run": r, "load": round(os.getloadavg()[0], 1), **row})
                with open(a.out, "a") as fh:
                    fh.write(json.dumps(rows[-1]) + "\n")
                shutil.rmtree(tmp, ignore_errors=True)
    print("| case | build | ok | wall s | CPU s | peak MiB | first byte s | requests | connections |\n|---|---|---|---|---|---|---|---|---|")
    for case in a.cases.split(","):
        for name, _ in builds:
            mine = [r for r in rows if (r["case"], r["build"]) == (case, name)]
            good = [r for r in mine if r["ok"]] or mine
            cell = lambda k: f"{statistics.median(r[k] for r in good):g} ({min(r[k] for r in good):g}–{max(r[k] for r in good):g})"
            print(f"| {case} | {name} | {sum(r['ok'] for r in mine)}/{len(mine)} | " + " | ".join(cell(k) for k in ("wall", "cpu", "rss_mb", "first_byte", "requests", "connections")) + " |")
            for e in {r["err"] for r in mine if r["err"]}:
                print("  error:", e)


if __name__ == "__main__":
    main()
