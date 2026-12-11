import json, sys, urllib.request, uuid
import os
B = os.environ.get("MARVEL_API_URL", "http://127.0.0.1:8080") + "/api/v1"
results = []
def call(method, path, body=None, token=None):
    data = json.dumps(body).encode() if body is not None else None
    req = urllib.request.Request(B + path, data=data, method=method)
    req.add_header("Accept", "application/json")
    if data is not None: req.add_header("Content-Type", "application/json")
    if token: req.add_header("Authorization", "Bearer " + token)
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            raw = r.read(); code = r.status
    except urllib.error.HTTPError as e:
        raw = e.read(); code = e.code
    except Exception as e:
        return 0, {"_exc": type(e).__name__}
    try: return code, json.loads(raw) if raw else None
    except Exception: return code, {"_raw": raw[:200].decode("ascii", "replace")}
def check(name, method, path, expect, body=None, token=None):
    code, js = call(method, path, body, token)
    ok = code in (expect if isinstance(expect, tuple) else (expect,))
    snippet = "" if ok else json.dumps(js)[:300].encode("ascii", "replace").decode()
    results.append((ok, name, code, snippet))
    return js
def get(d, *keys):
    for k in keys:
        if isinstance(d, dict) and k in d: return d[k]
    return None
email = f"e2e-{uuid.uuid4().hex[:8]}@example.com"; pw = "Sup3r-Secret-pass!"
r = check("register", "POST", "/auth/register", 201, {"email": email, "password": pw})
check("register duplicate", "POST", "/auth/register", 409, {"email": email, "password": pw})
def expect(name, ok, detail=""):
    results.append((bool(ok), name, 0, "" if ok else str(detail)[:300]))
expect("register defaults to user role", get(r or {}, "role") == "user", r)
esc = f"e2e-esc-{uuid.uuid4().hex[:8]}@example.com"
r2 = check("register asking for admin", "POST", "/auth/register", 201, {"email": esc, "password": pw, "role": "admin"}) or {}
expect("requested admin role is ignored", get(r2, "role") == "user", r2)
check("register bad body", "POST", "/auth/register", 400, {"nope": 1})
check("login wrong password", "POST", "/auth/login", 401, {"email": email, "password": "wrong-password-1"})
r = check("login", "POST", "/auth/login", 200, {"email": email, "password": pw}) or {}
tok = get(r, "access_token", "token"); rtok = get(r, "refresh_token")
if not tok: print("NO TOKEN in login response keys:", list(r.keys()) if isinstance(r, dict) else r); 
r = check("refresh", "POST", "/auth/refresh", 200, {"refresh_token": rtok or ""}) or {}
tok = get(r, "access_token", "token") or tok
T = tok
r = check("characters list", "GET", "/characters?page=1&limit=5", 200, token=T) or {}
items = get(r, "data", "items") or []
total = get(r, "total")
cid = items[0]["id"] if items else None
check("characters filter search", "GET", "/characters?search=man", 200, token=T)
c = check("character get", "GET", f"/characters/{cid}", 200, token=T) or {}
check("character get unknown", "GET", f"/characters/{uuid.uuid4()}", 404, token=T)
check("character get bad id", "GET", "/characters/not-a-uuid", (400, 404), token=T)
check("character powers", "GET", f"/characters/{cid}/powers", 200, token=T)
check("character update", "PUT", f"/characters/{cid}", 200, {"alias": get(c,"alias") or "X", "real_name": get(c,"real_name") or "Y", "description": "e2e updated", "alignment": "hero", "status": "active", "affiliation_id": None, "power_ids": []}, token=T)
t = check("team create", "POST", "/teams", 201, {"name": "E2E Team " + uuid.uuid4().hex[:6], "description": "d"}, token=T) or {}
tid = get(t, "id")
check("team list", "GET", "/teams?search=E2E", 200, token=T)
check("team get", "GET", f"/teams/{tid}", 200, token=T)
check("team update", "PUT", f"/teams/{tid}", 200, {"name": "E2E Team Renamed " + uuid.uuid4().hex[:6], "description": None}, token=T)
check("team delete", "DELETE", f"/teams/{tid}", 200, token=T)
check("team get after delete", "GET", f"/teams/{tid}", 404, token=T)
p = check("power create", "POST", "/powers", 201, {"name": "E2E Power " + uuid.uuid4().hex[:6], "description": None, "category": "energy"}, token=T) or {}
pid = get(p, "id")
check("power list", "GET", "/powers?category=energy", 200, token=T)
check("power get", "GET", f"/powers/{pid}", 200, token=T)
check("power update", "PUT", f"/powers/{pid}", 200, {"name": "E2E Power R " + uuid.uuid4().hex[:6], "description": "x", "category": "cosmic"}, token=T)
check("power delete", "DELETE", f"/powers/{pid}", 200, token=T)
a = check("appearance create", "POST", f"/characters/{cid}/appearances", 201, {"title": "E2E Film", "media_type": "film", "release_date": "2020-05-01"}, token=T) or {}
aid = get(a, "id")
check("appearance list", "GET", f"/characters/{cid}/appearances", 200, token=T)
check("appearance get", "GET", f"/appearances/{aid}", 200, token=T)
check("appearance update", "PUT", f"/appearances/{aid}", 200, {"title": "E2E Comic", "media_type": "comic", "release_date": None}, token=T)
check("appearance delete", "DELETE", f"/appearances/{aid}", 200, token=T)
fav = check("favorite add", "POST", f"/favorites/{cid}", (200, 201), {}, token=T) or {}
results.append((isinstance(fav, dict) and isinstance(fav.get("created_at"), str) and fav.get("character_id") == cid and "character" in fav, "favorite add response matches web app FavoriteResponse", 200, "" if isinstance(fav.get("created_at") if isinstance(fav, dict) else None, str) else json.dumps(fav)[:200]))
check("favorite list", "GET", "/favorites", 200, token=T)
rm = check("favorite remove", "DELETE", f"/favorites/{cid}", 200, token=T)
results.append((rm == {"deleted": True}, "favorite remove response matches DeleteResponse", 200, "" if rm == {"deleted": True} else json.dumps(rm)[:200]))
ro = check("roster create", "POST", "/rosters", 201, {"name": "E2E Roster"}, token=T) or {}
rid = get(ro, "id")
check("roster list", "GET", "/rosters", 200, token=T)
check("roster get", "GET", f"/rosters/{rid}", 200, token=T)
check("roster update", "PUT", f"/rosters/{rid}", 200, {"name": "E2E Roster 2"}, token=T)
check("roster add character", "POST", f"/rosters/{rid}/characters", (200, 201), {"character_id": cid}, token=T)
check("roster remove character", "DELETE", f"/rosters/{rid}/characters/{cid}", 200, token=T)
check("roster delete", "DELETE", f"/rosters/{rid}", 200, token=T)
check("sync search missing q", "GET", "/sync/search", 400, token=T)
r3 = check("second login", "POST", "/auth/login", 200, {"email": email, "password": pw}) or {}
T2 = get(r3, "access_token")
check("logout", "POST", "/auth/logout", 200, {"refresh_token": rtok or ""}, token=T)
check("token after logout", "GET", "/characters", 401, token=T)
check("refresh token after logout", "POST", "/auth/refresh", 401, {"refresh_token": rtok or ""})
check("logout again with revoked token", "POST", "/auth/logout", 401, token=T)
check("other session still works", "GET", "/characters", 200, token=T2)
check("logout without body", "POST", "/auth/logout", 200, token=T2)
check("second token after logout", "GET", "/characters", 401, token=T2)
print(f"characters total={total}")
for ok, name, code, snip in results:
    print(("PASS" if ok else "FAIL"), f"{code:>3}", name, snip)
print("passed", sum(r[0] for r in results), "of", len(results))
sys.exit(0 if all(r[0] for r in results) else 1)
