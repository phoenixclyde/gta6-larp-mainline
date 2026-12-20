#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Third-party COMMIT watcher for gta6-larp-mainline (stdlib only).

Why: our project's main job is porting good commits from the sibling GTA6 PC-port
projects (VODKA first, then vodka-rdna / tequila / LMB / Jaxe / Revive / BedLarp)
onto our mainline.  upstream_watch.py only tracks releases and branch head SHAs;
that misses individual fixes landing between releases.  This script tracks commits.

What it does:
  * reads mainline/sources.json (github entries) and mainline/thirdparty-state.json
  * for each repo: compares previous head -> current head (GitHub compare API) or,
    on first sight, lists commits since --since (default: 3 days ago)
  * keeps only commits touching code paths (crates/, shaders/, apps/, tools/)
  * writes mainline/thirdparty-commits.md: per repo, new code commits with SHA,
    time, area (gpu / shader / hle / core / ...), message and touched files
  * updates mainline/thirdparty-state.json (last_head per repo)
  * prints a short summary

Triage rule (docs/TRACKING.md): read the digest, check whether our tree already has
the equivalent, and if not add a BACKPORTS.md entry with source SHA + target files.
Each accepted backport = one commit + attribution + one single-variable test car.

Usage:
  python mainline/scripts/thirdparty_watch.py [--since 2026-12-18T00:00:00Z] [--dry-run]
  python mainline/scripts/thirdparty_watch.py --add owner/repo [--since ...]
         Append a newly discovered project to mainline/sources.json and scan it
         right away ("add as discovered"). Only repos with "commits": true in
         sources.json are commit-tracked (release-only entries stay in upstream_watch).
No scheduler: run on demand whenever a new project is found or before triage.
Env: GITHUB_TOKEN / GH_TOKEN (recommended; Actions provides secrets.GITHUB_TOKEN)
"""
import json
import os
import sys
import time
import urllib.error
import urllib.request
from datetime import datetime, timedelta, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)  # mainline/
SOURCES = os.path.join(ROOT, "sources.json")
STATE = os.path.join(ROOT, "thirdparty-state.json")
DIGEST = os.path.join(ROOT, "thirdparty-commits.md")
UA = "phoenixclyde-gta6-larp-mainline-tpwatch/1.0"

CODE_PREFIXES = ("crates/", "shaders/", "apps/", "tools/")
MAX_PAGES = 20  # 2026-12-20 audit: paginate history listings; never silently truncate
AREA_RULES = [
    ("gpu", ("crates/larp-gpu/",)),
    ("shader", ("crates/larp-shader/", "shaders/")),
    ("hle", ("crates/larp-hle/",)),
    ("core", ("crates/larp-core/", "crates/larp-loader/", "crates/larp-game/")),
]


def get_json(url, token=None, timeout=25):
    headers = {"User-Agent": UA, "Accept": "application/vnd.github+json"}
    if token:
        headers["Authorization"] = "Bearer " + token
    req = urllib.request.Request(url, headers=headers)
    with urllib.request.urlopen(req, timeout=timeout) as r:
        return json.loads(r.read().decode("utf-8", "replace"))


def safe(fn):
    try:
        return fn(), None
    except urllib.error.HTTPError as e:
        return None, "HTTP %s" % e.code
    except Exception as e:  # noqa: BLE001
        return None, type(e).__name__ + ": " + str(e)[:140]


def area_of(paths):
    for p in paths:
        for area, prefixes in AREA_RULES:
            if any(p.startswith(x) for x in prefixes):
                return area
    return "other"


def is_code(path):
    return any(path.startswith(x) for x in CODE_PREFIXES)


def short(msg):
    return (msg or "").splitlines()[0][:150] if msg else ""


def commit_files(c, repo, token):
    """Compare API embeds files on each commit; if absent, fetch commit detail."""
    if isinstance(c.get("files"), list):
        return [f.get("filename", "") for f in c["files"] if f.get("filename")]
    sha = (c.get("sha") or "")[:40]
    if not sha:
        return []
    last_err = None
    for attempt in range(3):  # transient network timeouts must not wedge the cursor
        j, err = safe(lambda: get_json(
            "https://api.github.com/repos/%s/commits/%s" % (repo, sha), token, timeout=40))
        if not err and isinstance(j, dict):
            return [f.get("filename", "") for f in (j.get("files") or []) if f.get("filename")]
        last_err = err or "bad json"
        if isinstance(err, str) and err.startswith("HTTP 4"):
            break  # not found / forbidden: retrying will not help
        time.sleep(0.5 + attempt)
    # 2026-12-20 audit: an HTTP error/rate-limit used to be swallowed as [] and the
    # commit misclassified as non-code while head advanced -> permanent loss.
    raise RuntimeError("commit %s detail failed for %s: %s" % (sha, repo, last_err))


def list_branch_commits(api, branch, token, want_total, boundary):
    """Paginated branch commit listing until `want_total` items or `boundary` SHA.

    Used when the compare API truncates its commit list (>=250 commits) or the
    previous head is no longer on the branch history (force-push / rebase).
    Fails closed (returns None, err) rather than returning a partial list that
    would let the caller advance the tracked head past unseen commits.
    """
    out = []
    seen = set()
    for page in range(1, MAX_PAGES + 1):
        lst, err = safe(lambda: get_json(
            api + "/commits?sha=%s&per_page=100&page=%d" % (branch, page), token))
        if err:
            return None, err
        if not isinstance(lst, list):
            return None, "unexpected commit listing payload"
        if not lst:
            break
        for c in lst:
            sha = c.get("sha") or ""
            if not sha or sha in seen:
                continue
            seen.add(sha)
            if boundary and sha == boundary:
                return out, None
            out.append(c)
            if want_total and len(out) >= want_total:
                return out, None
        if len(lst) < 100:
            break
    else:
        return None, "commit listing exceeded %d pages (truncated); refusing to advance head" % MAX_PAGES
    if want_total and len(out) < want_total:
        return None, "commit listing ended at %d of %d (rewritten history?); refusing to advance head" % (len(out), want_total)
    return out, None


def repo_new_commits(src, token, prev_head, since_iso):
    repo = src["repo"]
    api = "https://api.github.com/repos/" + repo
    meta, err = safe(lambda: get_json(api, token))
    if err or not isinstance(meta, dict):
        return None, err or "no repo meta"
    branch = meta.get("default_branch") or "main"
    head_j, err = safe(lambda: get_json(api + "/commits?per_page=1&sha=" + branch, token))
    head = None
    if not err and isinstance(head_j, list) and head_j:
        head = head_j[0].get("sha") or ""
    commits = []
    mode = "first-sight"
    if prev_head and prev_head != head:
        cmp_j, err = safe(lambda: get_json(api + "/compare/%s...%s" % (prev_head, branch), token))
        if not err and isinstance(cmp_j, dict):
            commits = cmp_j.get("commits") or []
            total = cmp_j.get("total_commits")
            if isinstance(total, int) and total > len(commits):
                # 2026-12-20 T-134: compare caps at 250 commits. Do NOT refuse and
                # stall the cursor forever (tequila v0.5.0 had 300): page the branch
                # history instead. Stop at total_commits, or at the merge base when
                # the old head was rewritten away (not an ancestor any more).
                boundary = prev_head
                mb = (cmp_j.get("merge_base_commit") or {}).get("sha")
                if mb and mb != prev_head:
                    boundary = mb
                commits, lerr = list_branch_commits(api, branch, token, total, boundary)
                if lerr:
                    return None, lerr
                mode = "compare-paged"
            else:
                mode = "compare"
        else:
            mode = "compare-failed:" + (err or "?")
    elif prev_head == head:
        mode = "unchanged"
    if mode.startswith("compare-failed") and prev_head:
        # The compare call itself failed/timed out: walk the branch history back to
        # the tracked head. Do NOT fall back to the 3-day --since window here (old
        # heads would silently lose commits); fail closed if the head is not found.
        commits, lerr = list_branch_commits(api, branch, token, None, prev_head)
        if lerr:
            return None, lerr
    elif mode.startswith("first-sight") or mode.startswith("compare-failed"):
        # list commits since the given time; PAGINATED. 2026-12-20 audit: a single
        # per_page=50 page truncated vodka/vodka-rdna/tequila (each >50 commits) and
        # head then advanced to latest, so the dropped history was gone forever.
        since = since_iso or (datetime.now(timezone.utc) - timedelta(days=3)).strftime("%Y-%m-%dT%H:%M:%SZ")
        commits = []
        for page in range(1, MAX_PAGES + 1):
            lst, err = safe(lambda: get_json(
                api + "/commits?sha=%s&since=%s&per_page=100&page=%d" % (branch, since, page), token))
            if err:
                return None, err
            if not isinstance(lst, list):
                break
            commits.extend(lst)
            if len(lst) < 100:
                break
        else:
            return None, "commit listing exceeded %d pages (truncated); refusing to advance head" % MAX_PAGES
    # Prefetch per-commit file lists concurrently: list-commits items carry no "files"
    # and sequential detail fetch took >9 min for the initial ~300 commits (2026-12-20).
    need = [c for c in commits if not isinstance(c.get("files"), list) and c.get("sha")]
    files_by_sha = {}
    if need:
        from concurrent.futures import ThreadPoolExecutor
        with ThreadPoolExecutor(max_workers=4) as ex:
            futs = {ex.submit(commit_files, c, repo, token): (c.get("sha") or "") for c in need}
            for fu, sha in futs.items():
                files_by_sha[sha] = fu.result()
    out = {"repo": repo, "name": src.get("name") or repo, "branch": branch,
           "head": head, "mode": mode, "new_total": len(commits), "code": []}
    for c in commits:
        if isinstance(c.get("files"), list):
            files = [f.get("filename", "") for f in c["files"] if f.get("filename")]
        else:
            files = files_by_sha.get(c.get("sha") or "")
            if files is None:
                files = commit_files(c, repo, token)
        code_files = [f for f in files if is_code(f)]
        if not code_files:
            continue
        cm = c.get("commit") or {}
        out["code"].append({
            "sha": (c.get("sha") or "")[:10],
            "time": ((cm.get("committer") or {}).get("date") or "")[:16].replace("T", " "),
            "msg": short(cm.get("message")),
            "area": area_of(code_files),
            "files": code_files[:6],
            "nfiles": len(code_files),
        })
    return out, None


def add_source(token, spec):
    """Append owner/repo to sources.json (idempotent). Returns the repo string."""
    spec = spec.strip().strip("/")
    if spec.count("/") != 1:
        raise SystemExit("--add needs owner/repo, got: %s" % spec)
    cfg = json.load(open(SOURCES, encoding="utf-8"))
    gh = cfg.setdefault("github", [])
    if any((s.get("repo") or "").lower() == spec.lower() for s in gh):
        print("already tracked:", spec)
        return spec
    meta, err = safe(lambda: get_json("https://api.github.com/repos/" + spec, token))
    if err or not isinstance(meta, dict):
        raise SystemExit("cannot read %s: %s" % (spec, err))
    desc = (meta.get("description") or "").strip().replace("\n", " ")[:140]
    lic = (meta.get("license") or {}).get("spdx_id") or "?"
    entry = {"id": spec.split("/")[-1].lower(), "repo": meta.get("full_name") or spec,
             "commits": True, "tier": "extended",
             "role": (desc or "added %s" % datetime.now(timezone.utc).strftime("%Y-%m-%d")) +
                     " (license %s; added %s)" % (lic, datetime.now(timezone.utc).strftime("%Y-%m-%d"))}
    gh.append(entry)
    with open(SOURCES, "w", encoding="utf-8", newline="\n") as f:
        json.dump(cfg, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print("added:", entry["repo"], "license=%s" % lic, "->", SOURCES)
    return entry["repo"]


def main():
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    dry = "--dry-run" in sys.argv
    if "--add" in sys.argv:
        i = sys.argv.index("--add")
        if i + 1 >= len(sys.argv):
            raise SystemExit("--add needs owner/repo")
        if dry:
            print("[dry-run] --add not applied:", sys.argv[i + 1])
        else:
            add_source(token, sys.argv[i + 1])
    since_iso = None
    if "--since" in sys.argv:
        i = sys.argv.index("--since")
        if i + 1 < len(sys.argv):
            since_iso = sys.argv[i + 1]

    cfg = json.load(open(SOURCES, encoding="utf-8"))
    prev_state = {}
    if os.path.exists(STATE):
        try:
            prev_state = json.load(open(STATE, encoding="utf-8")).get("repos", {})
        except Exception:  # noqa: BLE001
            prev_state = {}
    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    new_state = {"generated": now, "repos": dict(prev_state)}
    results = []
    for src in cfg.get("github", []):
        if not src.get("commits", True):
            continue
        repo = src["repo"]
        prev_head = (prev_state.get(repo) or {}).get("head")
        try:
            r, err = repo_new_commits(src, token, prev_head, since_iso)
        except Exception as e:  # noqa: BLE001  (fail closed: do NOT advance head)
            print("ERROR", repo, type(e).__name__ + ": " + str(e)[:160])
            continue
        if err or r is None:
            print("ERROR", repo, err)
            continue
        results.append(r)
        if r.get("head"):
            new_state["repos"][repo] = {"head": r["head"], "name": r["name"],
                                        "branch": r["branch"]}

    changed = any(r["mode"] != "unchanged" for r in results)
    total_code = sum(len(r["code"]) for r in results)
    print("thirdparty_watch: repos=%d changed=%s new-code-commits=%d"
          % (len(results), changed, total_code))
    for r in results:
        if r["mode"] != "unchanged":
            print("  %-28s %-10s new=%d code=%d" % (r["name"], r["mode"], r["new_total"], len(r["code"])))

    if not changed:
        return 0

    if total_code:
        lines = []
        lines.append("# Third-party commits — new code commits to triage (auto-generated)")
        lines.append("")
        lines.append("Generated: **%s** by `mainline/scripts/thirdparty_watch.py` (GitHub Actions `mainline-upstream-watch`). Do not edit by hand." % now)
        lines.append("")
        lines.append("Triage: for each commit decide whether our tree already has the equivalent; if not, add a `BACKPORTS.md` entry (source repo + SHA, target files, risk, one-variable test car). Rule: GPL-compatible + attribution + one commit + one car per change.")
        lines.append("")
        for r in results:
            if not r["code"]:
                continue
            lines.append("## %s — %d new code commit(s) (%s)" % (r["name"], len(r["code"]), r["mode"]))
            lines.append("")
            for c in r["code"]:
                fl = ", ".join(c["files"][:4]) + (" …" if c["nfiles"] > 4 else "")
                lines.append("- `%s` %s [%s] %s  _(files: %s)_" % (
                    c["sha"], c["time"], c["area"], c["msg"], fl))
            lines.append("")
        lines.append("## Latest heads")
        lines.append("")
        lines.append("| Repo | Head |")
        lines.append("|---|---|")
        for r in results:
            lines.append("| %s | `%s` |" % (r["name"], (r.get("head") or "")[:10]))
        lines.append("")
        if not dry:
            with open(DIGEST, "w", encoding="utf-8", newline="\n") as f:
                f.write("\n".join(lines) + "\n")
            print("wrote", DIGEST)
    # 2026-12-20 audit: write state LAST (after the digest is safely on disk); if the
    # digest write fails, the heads are NOT advanced and the commits are re-scanned.
    if not dry:
        with open(STATE, "w", encoding="utf-8", newline="\n") as f:
            json.dump(new_state, f, ensure_ascii=False, indent=2, sort_keys=True)
            f.write("\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
