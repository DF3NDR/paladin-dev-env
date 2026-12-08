import json, sys
def canon(x):
    if isinstance(x, dict):
        out = {k: canon(v) for k, v in x.items()}
        return out
    if isinstance(x, list):
        return [canon(v) for v in x]
    return x
def norm(x, path=""):
    # order-insensitive inside oneOf/anyOf (the only arrays D-04 ignores)
    if isinstance(x, dict):
        r = {}
        for k, v in x.items():
            nv = norm(v, path + "/" + k)
            if k in ("oneOf", "anyOf") and isinstance(nv, list):
                nv = sorted(nv, key=lambda e: json.dumps(e, sort_keys=True))
            r[k] = nv
        return r
    if isinstance(x, list):
        return [norm(v, path) for v in x]
    return x
old = json.load(open(sys.argv[1])); new = json.load(open(sys.argv[2]))
a, b = norm(old), norm(new)
print("strict-equal (order-sensitive):", old == new)
print("equal ignoring oneOf/anyOf order:", a == b)
print("equal ignoring ALL key and array order (sorted-keys, arrays as-is):", json.dumps(old, sort_keys=True) == json.dumps(new, sort_keys=True))
if a != b:
    def walk(p, q, path):
        if type(p) != type(q): print("DIFF type", path); return
        if isinstance(p, dict):
            for k in set(p) | set(q):
                if k not in p or k not in q: print("DIFF key", path + "/" + k)
                else: walk(p[k], q[k], path + "/" + k)
        elif isinstance(p, list):
            if len(p) != len(q): print("DIFF len", path)
            else:
                for i, (u, v) in enumerate(zip(p, q)): walk(u, v, f"{path}[{i}]")
        elif p != q: print("DIFF value", path, p, q)
    walk(a, b, "")
