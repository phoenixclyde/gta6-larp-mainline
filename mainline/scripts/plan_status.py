#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""plan_status.py - executable enforcer for the single-source task ledger.

Policy (2026-12-20, operator): `docs/TUNING-PLAN.md` is the ONLY task authority.
  R1 every discovered item is numbered (T-###) and recorded in its ledger;
  R2 every item carries a tracking record and an updated date;
  R3 all work is numbered there; overall progress + completion % is computed
     and recorded EACH round (history table);
  R4 no off-plan work: new work must get a T-### in the same round, otherwise
     it is not allowed to count as project work;
  R5 a priority-ordered queue contains EVERY numbered item (generated here,
     never hand-edited).

Ledger row format (in the markdown table under '## 0. 任务总账'):
  | T-001 | 组 | 事项 | 优先级 | 状态 | 来源/依据 | 跟踪记录 | 更新 |
States: DONE DOING NEXT TODO BLOCKED POOL CANCELLED
Priority: P0 > P1 > P2 > P3 > P4

Usage:
  python mainline/scripts/plan_status.py            # check only (exit 0 ok, 2 fail)
  python mainline/scripts/plan_status.py --render   # rewrite generated blocks
  python mainline/scripts/plan_status.py --render --note "summary of this round"
  python mainline/scripts/plan_status.py <path-to-TUNING-PLAN.md> [--render]

Generated blocks (between markers, do not edit by hand):
  <!-- QUEUE:START --> ... <!-- QUEUE:END -->
  <!-- PROGRESS:START --> ... <!-- PROGRESS:END -->
  <!-- HISTORY:START --> ... <!-- HISTORY:END -->
"""
import os
import re
import sys
import time

STATES = ("DONE", "DOING", "NEXT", "TODO", "BLOCKED", "POOL", "CANCELLED")
PRIOS = ("P0", "P1", "P2", "P3", "P4")
STATE_RANK = {"DOING": 0, "NEXT": 1, "TODO": 2, "BLOCKED": 3, "POOL": 4, "DONE": 5, "CANCELLED": 6}
# POOL = candidate pool / backlog: kept in the ledger, NOT in the exec queue,
# NOT counted in the completion denominator.
NON_ACTIVE = ("CANCELLED", "POOL")
ROW_RE = re.compile(r"^\|\s*(T-\d{3})\s*\|")
ID_RE = re.compile(r"^T-\d{3}$")


def find_plan():
    for a in sys.argv[1:]:
        if not a.startswith("--") and os.path.exists(a):
            return a
    here = os.path.dirname(os.path.abspath(__file__))
    d = here
    for _ in range(8):
        d = os.path.dirname(d)
        if os.path.isdir(os.path.join(d, "gta6-larp-mainline")) and os.path.isdir(os.path.join(d, "albus")):
            cand = os.path.join(d, "gta6-larp-mainline", "docs", "TUNING-PLAN.md")
            if os.path.exists(cand):
                return cand
    cand = os.path.join(os.path.dirname(here), "TUNING-PLAN.md")
    if os.path.exists(cand):
        return cand
    raise SystemExit("plan_status: TUNING-PLAN.md not found")


def parse_rows(text):
    rows = []
    errors = []
    seen = set()
    for ln in text.splitlines():
        if not ROW_RE.match(ln):
            continue
        cells = [c.strip() for c in ln.strip().strip("|").split("|")]
        # cells: ID, 组, 事项, 优先级, 状态, 来源, 跟踪记录, 更新
        if len(cells) != 8:
            errors.append("%s: expected 8 cells, got %d" % (cells[0], len(cells)))
            continue
        tid, grp, item, prio, state, source, record, updated = cells
        if not ID_RE.match(tid):
            errors.append("bad id: %s" % tid)
        if tid in seen:
            errors.append("duplicate id: %s" % tid)
        seen.add(tid)
        if prio not in PRIOS:
            errors.append("%s: bad priority %r" % (tid, prio))
        if state not in STATES:
            errors.append("%s: bad state %r" % (tid, state))
        for name, val in (("事项", item), ("来源", source), ("跟踪记录", record), ("更新", updated)):
            if not val:
                errors.append("%s: empty %s" % (tid, name))
        rows.append({"id": tid, "group": grp, "item": item, "prio": prio,
                     "state": state, "source": source, "record": record, "updated": updated})
    return rows, errors


def compute(rows):
    active = [r for r in rows if r["state"] != "CANCELLED"]
    counts = {s: sum(1 for r in rows if r["state"] == s) for s in STATES}
    n = len(active)
    done = counts["DONE"]
    doing = counts["DOING"]
    binary = (100.0 * done / n) if n else 0.0
    weighted = (100.0 * (done + 0.5 * doing) / n) if n else 0.0
    return counts, n, binary, weighted


def queue_lines(rows):
    order = sorted(rows, key=lambda r: (PRIOS.index(r["prio"]), STATE_RANK[r["state"]], r["id"]))
    exe = [r for r in order if r["state"] != "POOL"]
    pool = [r for r in order if r["state"] == "POOL"]
    out = ["| # | ID | 优先级 | 状态 | 事项 | 跟踪记录 |", "|---|---|---|---|---|---|"]
    for i, r in enumerate(exe, 1):
        out.append("| %d | %s | %s | %s | %s | %s |" % (i, r["id"], r["prio"], r["state"], r["item"], r["record"]))
    if pool:
        out.append("")
        out.append("候选池 POOL（未入队、不计完成率，仅留档；%d 项）：%s" % (
            len(pool), " ".join(r["id"][2:] for r in pool)))
    return out, exe, pool


def replace_block(text, tag, lines):
    start = "<!-- %s:START -->" % tag
    end = "<!-- %s:END -->" % tag
    i = text.find(start)
    j = text.find(end)
    if i < 0 or j < 0 or j < i:
        raise SystemExit("plan_status: marker block %s not found in plan" % tag)
    body = "\n".join(lines)
    return text[:i + len(start)] + "\n" + body + "\n" + text[j:]


def get_block(text, tag):
    start = "<!-- %s:START -->" % tag
    end = "<!-- %s:END -->" % tag
    i = text.find(start)
    j = text.find(end)
    if i < 0 or j < 0 or j < i:
        return None
    return text[i + len(start):j]


def history_rows(text):
    blk = get_block(text, "HISTORY") or ""
    rows = []
    for ln in blk.splitlines():
        if ln.startswith("| R-"):
            rows.append(ln.strip())
    return rows


def main():
    render = "--render" in sys.argv
    note = ""
    if "--note" in sys.argv:
        i = sys.argv.index("--note")
        if i + 1 < len(sys.argv):
            note = sys.argv[i + 1]
    plan = find_plan()
    text = open(plan, encoding="utf-8").read()
    rows, errors = parse_rows(text)
    if not rows:
        errors.append("no T-### ledger rows found")
    counts, n, binary, weighted = compute(rows)
    qlines, order, pool = queue_lines(rows)
    # validation: generated queue must contain exactly all non-POOL ledger IDs
    exec_ids = [r["id"] for r in rows if r["state"] != "POOL"]
    qids = [r["id"] for r in order]
    if len(qids) != len(exec_ids):
        errors.append("queue/ledger size mismatch")
    if len(set(qids)) != len(qids):
        errors.append("queue has duplicate ids")
    prev_q = get_block(text, "QUEUE") or ""
    prev_ids = re.findall(r"\|\s*(T-\d{3})\s*\|", prev_q)
    if not render and set(prev_ids) != set(exec_ids):
        errors.append("queue block out of sync with ledger (run --render)")

    now = time.strftime("%Y-%m-%d %H:%M")
    print("== plan_status: %s ==" % plan)
    exec_n = n - counts["POOL"]
    exec_pct = (100.0 * counts["DONE"] / exec_n) if exec_n else 0.0
    print("ledger: %d items | active(excl CANCELLED): %d | %s" % (
        len(rows), n, " ".join("%s=%d" % (s, counts[s]) for s in STATES)))
    print("completion: full DONE/active = %.1f%% | weighted = %.1f%% | exec(excl POOL) DONE/%d = %.1f%%" % (binary, weighted, exec_n, exec_pct))
    p0 = [r["id"] for r in order if r["prio"] == "P0" and r["state"] not in ("DONE", "CANCELLED")]
    p1 = [r["id"] for r in order if r["prio"] == "P1" and r["state"] not in ("DONE", "CANCELLED")]
    nxt = [r["id"] for r in order if r["state"] == "NEXT"]
    print("NEXT (queue head): %s" % (", ".join(nxt) or "none"))
    print("open P0: %s" % (", ".join(p0) or "none"))
    print("open P1: %s" % (", ".join(p1) or "none"))

    if errors:
        for e in errors:
            print("ERROR:", e)
        print("== FAIL (ledger inconsistency) ==")
        return 2

    if render:
        prog = ["Last computed: **%s** (by `mainline/scripts/plan_status.py`)" % now, ""]
        prog.append("- 总事项: %d（有效 %d，取消 %d，候选池 POOL %d）" % (len(rows), n, counts["CANCELLED"], counts["POOL"]))
        prog.append("- 状态: " + " · ".join("%s %d" % (s, counts[s]) for s in STATES))
        prog.append("- **总完成百分比（DONE/有效）: %.1f%%**；加权（DONE+0.5·DOING）: %.1f%%" % (binary, weighted))
        prog.append("- 执行队列未完成: DOING %d / NEXT %d / TODO %d / BLOCKED %d（POOL 候选池 %d 项另计）" % (
            counts["DOING"], counts["NEXT"], counts["TODO"], counts["BLOCKED"], counts["POOL"]))
        text = replace_block(text, "QUEUE", qlines)
        text = replace_block(text, "PROGRESS", prog)
        hist = history_rows(text)
        auto_note = note or "(见 §0 本轮记录)"
        hist.append("| R-%s-%02d | %s | %d/%d | %.1f%% (加权 %.1f%%) | %s |" % (
            time.strftime("%Y%m%d"), sum(1 for h in hist if h.startswith("| R-%s-" % time.strftime("%Y%m%d"))) + 1,
            now, counts["DONE"], n, binary, weighted, auto_note.replace("|", "/")))
        hlines = ["| 轮次 | 计算时间 | DONE/有效 | 总完成百分比 | 本轮摘要 |", "|---|---|---|---|---|"] + hist
        text = replace_block(text, "HISTORY", hlines)
        with open(plan, "w", encoding="utf-8", newline="\n") as f:
            f.write(text)
        print("rendered: queue(%d) + progress + history(%d rows) -> %s" % (len(rows), len(hist), plan))

    if errors:
        for e in errors:
            print("ERROR:", e)
        print("== FAIL ==")
        return 2
    print("== PASS ==")
    return 0 if not errors else 2


if __name__ == "__main__":
    sys.exit(main())
