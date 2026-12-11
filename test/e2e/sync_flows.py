import json, os, sys, urllib.request, uuid, subprocess
B = os.environ.get("MARVEL_API_URL", "http://127.0.0.1:8080") + "/api/v1"
DB_URL = os.environ.get("DATABASE_URL", "postgres://marvel:marvel@localhost/marvel")
tok_secret = ""
for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".env")):
    if l.strip().startswith("SUPERHERO_API_TOKEN"): tok_secret = l.split("=",1)[1].strip().strip('"\'')
def red(s): return s.replace(tok_secret, "<REDACTED>") if tok_secret else s
def call(m, p, body=None, t=None):
    d = json.dumps(body).encode() if body is not None else None
    r = urllib.request.Request(B+p, data=d, method=m)
    r.add_header("Accept","application/json")
    if d: r.add_header("Content-Type","application/json")
    if t: r.add_header("Authorization","Bearer "+t)
    try:
        with urllib.request.urlopen(r, timeout=60) as x: return x.status, json.loads(x.read() or b"null")
    except urllib.error.HTTPError as e:
        raw=e.read()
        try: return e.code, json.loads(raw)
        except Exception: return e.code, raw[:200].decode("ascii","replace")
def db(sql):
    return subprocess.run(["psql",DB_URL,"-Atc",sql],capture_output=True,text=True).stdout.strip()
res=[]
def rec(name, ok, code, extra=""): res.append((ok,name,code,red(extra)[:300].encode("ascii","replace").decode()))
email=f"sync-{uuid.uuid4().hex[:8]}@example.com"; pw="Sup3r-Secret-pass!"
call("POST","/auth/register",{"email":email,"password":pw})
c,j=call("POST","/auth/login",{"email":email,"password":pw}); T=j.get("access_token") if isinstance(j,dict) else None
before=int(db("select count(*) from characters"))
c,j=call("GET","/sync/search?q=batman",t=T)
n = len(j) if isinstance(j,list) else len(j.get("data",[])) if isinstance(j,dict) and "data" in j else None
rec("sync search batman", c==200, c, "" if c==200 else json.dumps(j))
if c==200: rec(f"  search returned {n} result(s), all with image_url", bool(n) and all(isinstance(x.get("image_url"), str) for x in (j if isinstance(j,list) else [])), c)
mid=int(db("select count(*) from characters"))
rec(f"  characters in DB {before} -> {mid}", mid>=before, 0)
c,j=call("GET","/sync/id/346",t=T)
rec("sync id 346 (Iron Man)", c==200, c, json.dumps(j)[:250])
img = j.get("image_url") if isinstance(j, dict) else None
rec("  synced character has image_url", isinstance(img, str) and img.startswith("http"), c, "" if img else json.dumps(j)[:200])
first_id = j.get("id") if isinstance(j, dict) else None
after=int(db("select count(*) from characters"))
c2,j2=call("GET","/sync/id/346",t=T)
again=int(db("select count(*) from characters"))
rec("sync id 346 again (idempotent)", c2==200 and again==after, c2, f"count {after}->{again}")
rec("  re-sync returns the same character id", isinstance(j2, dict) and j2.get("id") == first_id, c2)
c3,j3=call("GET",f"/characters/{first_id}",t=T)
rec("  character detail includes image_url", c3==200 and isinstance(j3.get("image_url"), str), c3)
c4,j4=call("GET","/characters?search=Iron&limit=50",t=T)
rec("  character list items include image_url key", c4==200 and all("image_url" in x for x in j4.get("data",[])), c4)
c,j=call("GET","/sync/id/999999",t=T)
rec("sync unknown id -> 404", c==404, c, json.dumps(j)[:250])
rec("  token not leaked in error body", tok_secret not in json.dumps(j), c)
c,j=call("GET","/sync/search?q=zzqqxxnomatch",t=T)
rec("sync search no match -> 200 []", c==200 and j==[], c, json.dumps(j)[:200])
c,j=call("GET","/sync/search?q=batman")
rec("sync search without token -> 401", c==401, c)
c,j=call("GET","/sync/search?q=%20",t=T)
rec("sync search blank q -> 400", c==400, c)
print("DB rows from sync:", db("select alias||' | '||coalesce(real_name,'') from characters where created_at > now() - interval '10 minutes' order by alias limit 10").replace("\n","; "))
for ok,n,c,e in res: print("PASS" if ok else "FAIL", c, n, e)
print("passed", sum(r[0] for r in res), "of", len(res))
sys.exit(0 if all(r[0] for r in res) else 1)
