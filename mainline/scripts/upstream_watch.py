#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Upstream watcher for gta6-larp-mainline (stdlib only).

Reads mainline/sources.json, queries:
  * Gitea API for larpcity/larp (commits on main, tags, releases)
  * GitHub API for the tracked forks (repo pushed_at, latest release, latest commit)
and rewrites:
  mainline/upstream-status.json   (snapshot + change flags)
  mainline/upstream-status.md     (table + CHANGED section)

Never fails the job for one unreachable source (records the error in the row).
Run:  python mainline/scripts/upstream_watch.py [--check]
  --check : exit 1 if anything changed vs the previous snapshot (for local use).
Optional env: GITHUB_TOKEN (higher GitHub rate limit in Actions).
"""
import json
import os
import sys
import urllib.error
import urllib.request
from datetime import datetime, timezone

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)  # mainline/
SOURCES = os.path.join(ROOT, "sources.json")
SNAP_JSON = os.path.join(ROOT, "upstream-status.json")
SNAP_MD = os.path.join(ROOT, "upstream-status.md")
UA = "phoenixclyde-gta6-larp-mainline-watch/1.0"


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
        return None, type(e).__name__ + ": " + str(e)[:120]


def short(msg):
    return (msg or "").splitlines()[0][:110] if msg else ""


def watch_gitea(src):
    base = src["base"].rstrip("/")
    repo = src["repo"]
    branch = src.get("branch", "main")
    api = "%s/api/v1/repos/%s" % (base, repo)
    out = {"kind": "gitea", "name": src["name"], "url": "%s/%s" % (base, repo), "errors": []}
    j, err = safe(lambda: get_json("%s/commits?limit=1&sha=%s" % (api, branch)))
    if err:
        out["errors"].append("commits " + err)
    elif isinstance(j, list) and j:
        c = j[0]
        out["commit"] = c.get("sha", "")[:10]
        out["commit_time"] = (c.get("commit", {}).get("committer", {}) or {}).get("date") or c.get("created", "")
        out["commit_msg"] = short((c.get("commit", {}) or {}).get("message", ""))
    j, err = safe(lambda: get_json("%s/tags?limit=3" % api))
    if err:
        out["errors"].append("tags " + err)
    elif isinstance(j, list) and j:
        out["version"] = j[0].get("name", "")
        out["version_time"] = ""
    j, err = safe(lambda: get_json("%s/releases?limit=1" % api))
    if not err and isinstance(j, list) and j:
        r = j[0]
        if r.get("tag_name"):
            out["version"] = r["tag_name"]
        out["version_time"] = r.get("published_at") or r.get("created_at") or ""
    j, err = safe(lambda: get_json(api))
    if not err and isinstance(j, dict):
        out["pushed_at"] = j.get("updated_at", "")
    return out


def watch_github(src, token):
    repo = src["repo"]
    api = "https://api.github.com/repos/" + repo
    out = {"kind": "github", "name": repo, "url": "https://github.com/" + repo, "errors": []}
    j, err = safe(lambda: get_json(api, token))
    if err:
        out["errors"].append("repo " + err)
    elif isinstance(j, dict):
        out["pushed_at"] = j.get("pushed_at") or j.get("updated_at") or ""
        out["default_branch"] = j.get("default_branch", "main")
        out["stars"] = j.get("stargazers_count")
    j, err = safe(lambda: get_json(api + "/releases?per_page=10", token))
    if err:
        out["errors"].append("releases " + err)
    elif isinstance(j, list) and j:
        # pick the newest published, non-draft release (API order is not guaranteed)
        rels = [r for r in j if not r.get("draft")]
        if rels:
            r = max(rels, key=lambda x: x.get("published_at") or x.get("created_at") or "")
            out["version"] = r.get("tag_name", "")
            out["version_time"] = r.get("published_at") or r.get("created_at") or ""
            out["version_name"] = short(r.get("name", ""))
    branch = out.get("default_branch", "main")
    j, err = safe(lambda: get_json(api + "/commits?per_page=1&sha=" + branch, token))
    if err:
        out["errors"].append("commits " + err)
    elif isinstance(j, list) and j:
        c = j[0]
        out["commit"] = c.get("sha", "")[:10]
        out["commit_time"] = (c.get("commit", {}).get("committer", {}) or {}).get("date", "")
        out["commit_msg"] = short((c.get("commit", {}) or {}).get("message", ""))
    return out


def main():
    check = "--check" in sys.argv
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    cfg = json.load(open(SOURCES, encoding="utf-8"))
    prev = {}
    if os.path.exists(SNAP_JSON):
        try:
            prev = json.load(open(SNAP_JSON, encoding="utf-8")).get("sources", {})
        except Exception:  # noqa: BLE001
            prev = {}

    now = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    snap = {}
    changed = []
    for src in cfg.get("gitea", []):
        s = watch_gitea(src)
        snap[src["id"]] = s
    for src in cfg.get("github", []):
        s = watch_github(src, token)
        snap[src["id"]] = s

    # If one source failed this run (rate limit, timeout), keep the previous values
    # for the fields we could not read, so a transient error never looks like a change.
    for sid, s in snap.items():
        p = prev.get(sid) or {}
        for k in ("version", "version_time", "version_name", "commit", "commit_time",
                  "commit_msg", "pushed_at", "stars", "default_branch"):
            if not s.get(k) and p.get(k):
                s[k] = p[k]
                s["stale"] = True
        if p and any(p.get(k) != s.get(k) for k in ("version", "version_time", "commit", "commit_time", "pushed_at")):
            changed.append((sid, s))

    doc = {"generated": now, "sources": snap}
    with open(SNAP_JSON, "w", encoding="utf-8", newline="\n") as f:
        json.dump(doc, f, ensure_ascii=False, indent=2, sort_keys=True)
        f.write("\n")

    def fmt(ts):
        return (ts or "").replace("T", " ")[:16]

    lines = []
    lines.append("# Upstream status (auto-generated)")
    lines.append("")
    lines.append("Generated: **%s** by `mainline/scripts/upstream_watch.py` (workflow `mainline-upstream-watch`). Do not edit by hand." % now)
    lines.append("")
    if changed:
        lines.append("## CHANGED since previous snapshot")
        lines.append("")
        for sid, s in changed:
            p = prev.get(sid) or {}
            lines.append("- **%s**: version `%s` → `%s`, commit `%s` → `%s` (%s)" % (
                s["name"], p.get("version", "?"), s.get("version", "?"),
                p.get("commit", "?"), s.get("commit", "?"), s.get("commit_time", "")))
        lines.append("")
    else:
        lines.append("No changes since previous snapshot.")
        lines.append("")
    lines.append("| Project | Latest version | Version time | Latest commit | Commit time | Commit |")
    lines.append("|---|---|---|---|---|---|")
    for sid, s in snap.items():
        err = ("; ⚠ " + ", ".join(s.get("errors", []))) if s.get("errors") else ""
        lines.append("| [%s](%s) | %s | %s | `%s` | %s | %s%s |" % (
            s["name"], s["url"], s.get("version", "?"), fmt(s.get("version_time")),
            s.get("commit", "?"), fmt(s.get("commit_time")), s.get("commit_msg", ""), err))
    lines.append("")
    lines.append("Next step when CHANGED: update `PROJECTS.md` / `BACKPORTS.md` and run the manual checklist in `TRACKING.md`.")
    with open(SNAP_MD, "w", encoding="utf-8", newline="\n") as f:
        f.write("\n".join(lines) + "\n")
    print("wrote", SNAP_MD, "- changed:", len(changed))
    for sid, s in changed:
        print("  CHANGED", sid, s.get("version"), s.get("commit"))
    if check and changed:
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
