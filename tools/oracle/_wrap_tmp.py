import re
import sys

W = 100


def chunks(body):
    out, cur, ins, i = [], "", False, 0
    while i < len(body):
        c = body[i]
        cur += c
        if c == '"':
            ins = not ins
        elif c == "," and not ins and i + 1 < len(body) and body[i + 1] == " ":
            out.append(cur)
            cur = ""
            i += 1
        i += 1
    if cur:
        out.append(cur)
    return out


def split_string(prefix, lit, suffix, ind, cont):
    raw = lit.startswith('r"')
    q = 2 if raw else 1
    content = lit[q:-1]
    lines, first = [], True
    lead = ind + prefix
    while True:
        lead_len = len(lead) + q + 1
        room = W - lead_len
        if len(content) + len(suffix) <= room:
            lines.append(lead + ("r" if raw else "") + '"' + content + '"' + suffix)
            break
        cut = max(room, 20)
        if cut >= len(content):
            cut = len(content) // 2
        sp = content.rfind(" ", 0, cut)
        if sp > 10:
            cut = sp + 1
        while content[cut - 1] == "\\":
            cut -= 1
        lines.append(lead + ("r" if raw else "") + '"' + content[:cut] + '"')
        content = content[cut:]
        lead = cont
    return lines


def wrap(line):
    ind = re.match(r" *", line).group(0)
    body = line[len(ind):]
    cont = ind + ("    " if body.startswith('"') else "  ")
    cs = chunks(body)
    out, cur = [], ind
    first_line = True
    for ch in cs:
        piece = ch if cur.strip() == "" else " " + ch
        if len(cur) + len(piece.rstrip()) <= W:
            cur += piece
            continue
        if cur.strip():
            out.append(cur.rstrip())
            cur = cont
            piece = ch
            if len(cur) + len(piece.rstrip()) <= W:
                cur += piece
                continue
        m = re.search(r'r?"[^"]*"', ch)
        if not m:
            cur += piece
            continue
        pre, lit, suf = ch[: m.start()], m.group(0), ch[m.end():].rstrip()
        out.extend(split_string(pre, lit, suf, cur[: len(cur) - len(cur.lstrip())], cont))
        cur = cont
        if out and False:
            pass
        # last line stays in out; reopen it for packing
        cur = out.pop()
    if cur.strip():
        out.append(cur.rstrip())
    return out


src = open(sys.argv[1]).read().split("\n")
res = []
for ln in src:
    if len(ln) > W and '"' in ln:
        res.extend(wrap(ln))
    else:
        res.append(ln)
open(sys.argv[2], "w").write("\n".join(res))
