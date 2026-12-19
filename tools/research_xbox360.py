#!/usr/bin/env python3
"""Discover and inspect public Xbox 360 research repositories, not console dumps."""
import json
import os
import urllib.parse
import urllib.request
from datetime import datetime, timezone

QUERIES = [
    "xbox 360 reverse engineering research",
    "xbox 360 file format parser",
    "xbox 360 NAND filesystem documentation",
    "xbox 360 XEX STFS XDVDFS",
    "xbox 360 emulator hardware documentation",
]
HEADERS = {"Accept": "application/vnd.github+json", "User-Agent": "360str2EMU-research"}
token = os.environ.get("GITHUB_TOKEN")
if token:
    HEADERS["Authorization"] = f"Bearer {token}"

def request(url):
    req = urllib.request.Request(url, headers=HEADERS)
    return urllib.request.urlopen(req, timeout=20)

def get_json(url):
    with request(url) as response:
        return json.load(response)

def get_text(url):
    req = urllib.request.Request(url, headers={"User-Agent": "360str2EMU-research"})
    with urllib.request.urlopen(req, timeout=20) as response:
        return response.read(160_000).decode("utf-8", errors="replace")

results = {}
for query in QUERIES:
    url = "https://api.github.com/search/repositories?" + urllib.parse.urlencode(
        {"q": query, "sort": "updated", "per_page": 8}
    )
    try:
        data = get_json(url)
        for repo in data.get("items", []):
            results[repo["full_name"]] = {
                "name": repo["full_name"],
                "url": repo["html_url"],
                "description": repo.get("description") or "",
                "license": (repo.get("license") or {}).get("spdx_id", "unspecified"),
                "stars": repo.get("stargazers_count", 0),
                "updated": repo.get("updated_at"),
                "topics": repo.get("topics", []),
                "default_branch": repo.get("default_branch", "main"),
            }
    except Exception as exc:
        print(f"Search failed for {query!r}: {exc}")

inspected = []
for item in sorted(results.values(), key=lambda row: row["stars"], reverse=True)[:20]:
    owner, repo_name = item["name"].split("/", 1)
    branch = urllib.parse.quote(item["default_branch"], safe="")
    readme_url = f"https://raw.githubusercontent.com/{owner}/{repo_name}/{branch}/README.md"
    try:
        item["readme_excerpt"] = get_text(readme_url)[:12_000]
        inspected.append(item["name"])
    except Exception:
        item["readme_excerpt"] = "(No root README.md could be retrieved.)"

report = {
    "generated_utc": datetime.now(timezone.utc).isoformat(),
    "scope": "Public research/source repositories and README text only. No firmware, NAND, game, key, or copyrighted dump files are downloaded.",
    "repositories": sorted(results.values(), key=lambda item: (item["stars"], item["updated"] or ""), reverse=True),
    "readmes_inspected": inspected,
}
os.makedirs("research-output", exist_ok=True)
os.makedirs("docs/research", exist_ok=True)
with open("research-output/xbox360-research-index.json", "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2)

report_path = "docs/research/INDEX.md"
with open(report_path, "w", encoding="utf-8") as f:
    f.write("# Xbox 360 public research index\n\n")
    f.write(f"Generated: {report['generated_utc']}\n\n")
    f.write("> Discovery and README inspection only. This workflow does not collect or redistribute console firmware, NAND images, game files, keys, or other copyrighted dumps.\n\n")
    for item in report["repositories"]:
        f.write(f"## [{item['name']}]({item['url']})\n")
        f.write(f"- Stars: {item['stars']} | License: {item['license']} | Updated: {item['updated']}\n")
        f.write(f"- {item['description']}\n\n")
        f.write("<details><summary>README excerpt (first 12,000 characters)</summary>\n\n")
        f.write(item["readme_excerpt"] + "\n\n</details>\n\n")
print(f"Indexed {len(results)} repositories; inspected {len(inspected)} README files.")
