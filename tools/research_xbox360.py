#!/usr/bin/env python3
"""Discover public Xbox 360 reverse-engineering references; never downloads console dumps."""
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

def get(url):
    req = urllib.request.Request(url, headers=HEADERS)
    with urllib.request.urlopen(req, timeout=20) as response:
        return json.load(response)

results = {}
for query in QUERIES:
    url = "https://api.github.com/search/repositories?" + urllib.parse.urlencode(
        {"q": query, "sort": "updated", "per_page": 8}
    )
    try:
        data = get(url)
        for repo in data.get("items", []):
            results[repo["full_name"]] = {
                "name": repo["full_name"],
                "url": repo["html_url"],
                "description": repo.get("description") or "",
                "license": (repo.get("license") or {}).get("spdx_id", "unspecified"),
                "stars": repo.get("stargazers_count", 0),
                "updated": repo.get("updated_at"),
                "topics": repo.get("topics", []),
            }
    except Exception as exc:
        print(f"Search failed for {query!r}: {exc}")

report = {
    "generated_utc": datetime.now(timezone.utc).isoformat(),
    "scope": "Public research/source repositories only; no firmware, NAND, game, or copyrighted dump files are downloaded.",
    "repositories": sorted(results.values(), key=lambda item: (item["stars"], item["updated"] or ""), reverse=True),
}
os.makedirs("research-output", exist_ok=True)
with open("research-output/xbox360-research-index.json", "w", encoding="utf-8") as f:
    json.dump(report, f, indent=2)
with open("research-output/xbox360-research-index.md", "w", encoding="utf-8") as f:
    f.write("# Xbox 360 public research index\n\n")
    f.write(f"Generated: {report['generated_utc']}\n\n")
    f.write("> Discovery index only. It does not collect or redistribute console firmware, NAND images, game files, keys, or other copyrighted dumps.\n\n")
    for item in report["repositories"]:
        f.write(f"## [{item['name']}]({item['url']})\n")
        f.write(f"- Stars: {item['stars']} | License: {item['license']} | Updated: {item['updated']}\n")
        f.write(f"- {item['description']}\n\n")
print(f"Indexed {len(results)} public repositories.")
