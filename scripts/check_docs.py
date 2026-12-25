"""Check tracked documentation without fetching third-party content."""
import json
import re
import subprocess
from pathlib import Path

files = subprocess.check_output(["git", "ls-files", "*.md"], text=True).splitlines()
docs = {Path(f).resolve(): Path(f).read_text(encoding="utf-8") for f in files}
links = 0
for path, source in docs.items():
    for target in re.findall(r"\]\(([^)]+)\)", source):
        if target.startswith("https://"):
            continue
        name, _, anchor = target.partition("#")
        dest = (path.parent / name).resolve() if name else path
        assert dest in docs, (path.name, target)
        headings = re.findall(r"^#+ (.+)", docs[dest], re.M)
        if anchor:
            assert anchor in [re.sub(r"[^\w -]", "", h.lower()).replace(" ", "-")
                              for h in headings], (path.name, target)
        links += 1
    for example in re.findall(r"```json\n(.*?)```", source, re.S):
        json.loads(example)
ids = re.findall(r"^\| ([A-Z]+-\d+) \|", docs[Path("FEATURES.md").resolve()], re.M)
assert ids and len(ids) == len(set(ids))
print(f"{len(files)} documents, {links} internal links, {len(ids)} unique feature IDs")
