import json
import os
import sys
import urllib.error
import urllib.request
import uuid

B = os.environ.get("MARVEL_API_URL", "http://127.0.0.1:8080") + "/api/v1"
results = []


def call(method, path, body=None, token=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(B + path, data=data, method=method)
    req.add_header("Accept", "application/json")
    if data is not None:
        req.add_header("Content-Type", "application/json")
    if token:
        req.add_header("Authorization", "Bearer " + token)
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            raw = r.read()
            code = r.status
    except urllib.error.HTTPError as e:
        raw = e.read()
        code = e.code
    except Exception as e:
        return 0, {"_exc": type(e).__name__}
    try:
        return code, json.loads(raw) if raw else None
    except Exception:
        return code, {"_raw": raw[:200].decode("ascii", "replace")}


def check(name, method, path, expect, body=None, token=None):
    code, js = call(method, path, body, token)
    ok = code in (expect if isinstance(expect, tuple) else (expect,))
    results.append((ok, name, code, "" if ok else json.dumps(js)[:300]))
    return js if isinstance(js, dict) or isinstance(js, list) else {}


def expect(name, ok, detail=""):
    results.append((bool(ok), name, 0, "" if ok else str(detail)[:300]))


email = f"e2e-cal-{uuid.uuid4().hex[:8]}@example.com"
pw = "Sup3r-Secret-pass!"
check("register", "POST", "/auth/register", 201, {"email": email, "password": pw})
T = check("login", "POST", "/auth/login", 200, {"email": email, "password": pw}).get("access_token")

check("releases need a token", "GET", "/releases?start=2026-12-13&end=2026-12-19", 401)
week = check("week range", "GET", "/releases?start=2026-12-13&end=2026-12-19", 200, token=T)
expect("week has demo comics and Doomsday", week.get("count", 0) >= 5
       and any(r["title"] == "Avengers: Doomsday" for r in week.get("releases", [])), week.get("count"))
month = check("month range", "GET", "/releases?start=2026-12-01&end=2026-12-31", 200, token=T)
expect("month >= week", month.get("count", 0) >= week.get("count", 0), month.get("count"))
year = check("year range", "GET", "/releases?start=2026-01-01&end=2026-12-31", 200, token=T)
expect("year >= month", year.get("count", 0) >= month.get("count", 0), year.get("count"))
movies = check("movies only", "GET", "/releases?start=2008-01-01&end=2008-12-31&kind=movie", 200, token=T)
expect("2008 has Iron Man", any(r["title"] == "Iron Man" for r in movies.get("releases", [])), movies)
expect("variants hidden by default", not any(r["is_variant"] for r in month.get("releases", [])))
variants = check("with variants", "GET", "/releases?start=2026-12-01&end=2026-12-31&variants=true", 200, token=T)
expect("variants add rows", variants.get("count", 0) >= month.get("count", 0))
summary = check("year summary", "GET", "/releases/summary?start=2026-01-01&end=2026-12-31", 200, token=T)
expect("summary is per day", len(summary.get("days", [])) > 0, summary)
check("range over a year rejected", "GET", "/releases?start=2026-01-01&end=2027-06-30", 400, token=T)
check("end before start rejected", "GET", "/releases?start=2026-12-19&end=2026-12-13", 400, token=T)
check("bad date rejected", "GET", "/releases?start=2026-13-01&end=2026-12-31", 400, token=T)
rid = next((r["id"] for r in week.get("releases", [])), None)
one = check("release detail", "GET", f"/releases/{rid}", 200, token=T)
expect("detail has characters list", isinstance(one.get("characters"), list), one)
check("unknown release", "GET", f"/releases/{uuid.uuid4()}", 404, token=T)
status = check("sync status", "GET", "/sync/releases/status", 200, token=T)
expect("status has OMDb budget", "omdb_daily_budget" in status, status)
check("movie sync needs admin", "POST", "/sync/releases/movies", 403, token=T)
check("comic sync needs admin", "POST", "/sync/releases/comics", 403, token=T)
health = check("health", "GET", "/health", 200)
expect("health shows releases", "releases" in health, health)

for ok, name, code, snip in results:
    print(("PASS" if ok else "FAIL"), f"{code:>3}", name, snip)
print("passed", sum(r[0] for r in results), "of", len(results))
sys.exit(0 if all(r[0] for r in results) else 1)
