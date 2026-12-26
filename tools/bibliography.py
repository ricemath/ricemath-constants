"""Register of sources and methods for each public function.

Usage: python3 -I tools/bibliography.py [--check | --write] [--root DIR]

Reads docs/bibliography/works.toml, functions.toml, first-gaps.txt, docs/missing-citations.txt
and docs/methods/*.md. --write makes docs/bibliography/works.bib, docs/pages/bibliography.md,
the `# References` part of the rustdoc, the `- Sources:` lines of docs/pages/functions.md and
the counts line of README.md. --check reports each fault with the name and what to write.
"""
import re
import sys
import tomllib
from itertools import starmap
from pathlib import Path

# Source files whose public functions the register covers. Add a file when its row is done.
MODULES = ["lib", "lookup", "named", "uncertain", "years"]
KINDS = {"published", "textbook", "derived", "definition", "algorithm", "constants", "same-as"}
WORK_KINDS = {"paper", "book", "standard", "report", "dataset", "web", "code"}
READS = {"direct", "via", "none"}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
RANK = {"none": 0, "via": 1, "direct": 2}
START, END = "<!-- bibliography:start -->", "<!-- bibliography:end -->"


def slug(heading: str) -> str:
    return re.sub(r"[^\w\- ]", "", heading.strip().lower()).replace(" ", "-")


def public_functions(root: Path) -> list[str]:
    """Names of the public functions: `name` or `Type::method` (inherent impls only)."""
    names = []
    for mod in MODULES:
        owner = None
        path = root / "src" / f"{mod}.rs"
        if not path.is_file():
            continue
        for line in path.read_text().splitlines():
            m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
            if m:
                owner = m[1]
            elif re.match(r"impl\b", line) or re.match(r"(mod|pub enum|pub struct)\b", line):
                owner = None
            m = re.match(r"(    )?pub (?:const )?fn (\w+)", line)
            if m:
                if m[1] and owner:
                    names.append(f"{owner}::{m[2]}")
                elif not m[1]:
                    names.append(m[2])
    return names


def load(root: Path):
    works = tomllib.loads((root / "docs/bibliography/works.toml").read_text())
    funcs = tomllib.loads((root / "docs/bibliography/functions.toml").read_text())
    gaps = {}
    for line in (root / "docs/missing-citations.txt").read_text().splitlines():
        if line.strip():
            name, _, reason = line.partition("\t")
            gaps[name] = reason
    first = {n.strip() for n in (root / "docs/bibliography/first-gaps.txt").read_text().splitlines() if n.strip()}
    return works, funcs, gaps, first


def entry_for(funcs: dict, name: str):
    if name in funcs:
        return funcs[name]
    if "::" in name and name.split("::")[0] + "::*" in funcs:
        return funcs[name.split("::")[0] + "::*"]
    return None


def headings(root: Path, method: str):
    path, _, anchor = method.partition("#")
    f = root / path
    if not f.is_file():
        return None
    found = {slug(m[1]) for m in re.finditer(r"^#+\s+(.*)$", f.read_text(), re.MULTILINE)}
    return anchor in found


def is_complete(funcs: dict, name: str, e: dict) -> bool:
    kind = e.get("kind")
    if kind == "same-as":
        other = e.get("of", "")
        t = entry_for(funcs, other)
        return t is not None and other != name and t.get("kind") != "same-as" and is_complete(funcs, other, t)
    if kind in ("definition", "derived"):
        return True
    refs = e.get("refs", [])
    return any(r.get("locator", "missing") != "missing" and r.get("read") in ("direct", "via") for r in refs)


def check_works(works: dict) -> list[str]:
    errs = []
    for key, w in works.items():
        if w.get("kind") not in WORK_KINDS:
            errs.append(f"work {key}: kind must be one of {sorted(WORK_KINDS)}")
        for field in ("authors", "title", "year", "checked"):
            if field not in w:
                errs.append(f"work {key}: missing {field}")
    return errs


def check_refs(key: str, e: dict, works: dict) -> list[str]:
    errs = []
    for r in e.get("refs", []):
        if r.get("work") not in works:
            errs.append(f"{key}: ref names work {r.get('work')!r} that is not in works.toml")
        if r.get("read") not in READS:
            errs.append(f"{key}: ref read must be direct, via or none")
        if r.get("role") not in ROLES:
            errs.append(f"{key}: ref role must be one of {sorted(ROLES)}")
        if r.get("read") == "via" and r.get("via") not in works:
            errs.append(f"{key}: ref with read via needs `via` = the key of the work that was read")
        if r.get("read") in ("direct", "via") and r.get("locator", "missing") in ("", "missing"):
            errs.append(f"{key}: a direct or via ref needs a locator; write it or set read to none")
    return errs


def check_entry(root: Path, key: str, e: dict, works: dict, funcs: dict, public: list[str]) -> list[str]:
    errs = []
    if key.endswith("::*"):
        if not any(p.startswith(key[:-1]) for p in public):
            errs.append(f"{key}: no such function in src/")
    elif key not in public:
        errs.append(f"{key}: no such function in src/; remove the entry")
    if e.get("kind") not in KINDS:
        errs.append(f"{key}: kind must be one of {sorted(KINDS)}")
    if e.get("kind") == "same-as":
        if entry_for(funcs, e.get("of", "")) is None:
            errs.append(f"{key}: `of` must name a function that has an entry")
        return errs
    method = e.get("method")
    if not method:
        errs.append(f"{key}: no `method`; write \"docs/methods/<module>.md#<heading>\"")
    elif headings(root, method) is not True:
        errs.append(f"{key}: heading missing for {method}; write the section in docs/methods/")
    return errs + check_refs(key, e, works)


def check_funcs(root: Path, works: dict, funcs: dict, public: list[str]) -> list[str]:
    errs = []
    for key, e in funcs.items():
        errs += check_entry(root, key, e, works, funcs, public)
    return errs


def check_gaps(funcs: dict, gaps: dict, first: set, public: list[str]) -> list[str]:
    errs = [f"{n}: not in docs/bibliography/first-gaps.txt; the gap list only gets shorter, close it with an entry"
            for n in gaps if n not in first]
    for name in public:
        e = entry_for(funcs, name)
        if e is None:
            if name not in gaps:
                errs.append(f"{name}: no entry; add [\"{name}\"] to docs/bibliography/functions.toml or a line to docs/missing-citations.txt")
            continue
        done = is_complete(funcs, name, e)
        if done and name in gaps:
            errs.append(f"{name}: complete, but in docs/missing-citations.txt; remove the line")
        if not done and name not in gaps:
            errs.append(f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt")
    return errs


def check(root: Path) -> list[str]:
    works, funcs, gaps, first = load(root)
    public = public_functions(root)
    errs = check_gaps(funcs, gaps, first, public)
    errs += check_funcs(root, works, funcs, public)
    errs += check_works(works)
    errs += check_specs(root, works, funcs)
    if not errs:
        for path, text in outputs(root, works, funcs, gaps, public).items():
            f = root / path
            if not f.is_file() or f.read_text() != text:
                errs.append(f"{path}: differs from what --write gives; run python3 -I tools/bibliography.py --write")
    return errs


def check_specs(root: Path, works: dict, funcs: dict) -> list[str]:
    """A spec citation `work: <key>` names a work, and its `read` is not above the register."""
    errs = []
    best = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            best[r.get("work")] = max(best.get(r.get("work"), 0), RANK.get(r.get("read"), 0))
    for spec in sorted((root / "spec").rglob("*.y*ml")):
        lines = spec.read_text().splitlines()
        for i, line in enumerate(lines):
            m = re.match(r"\s*-?\s*work:\s*(\S+)", line)
            if not m:
                continue
            if m[1] not in works:
                errs.append(f"{spec.name}: work {m[1]} is not in works.toml")
                continue
            for nxt in lines[i + 1:i + 4] + lines[max(0, i - 3):i]:
                r = re.match(r"\s*-?\s*read:\s*(\w+)", nxt)
                if r and RANK.get(r[1], 0) > best.get(m[1], 0):
                    errs.append(f"{spec.name}: read {r[1]} for {m[1]} is more than the register says")
    return errs


def short(w: dict) -> str:
    a = w.get("authors", [])
    who = a[0].split(",")[0] if a else "?"
    if len(a) > 1:
        who += " et al."
    return f"{who} ({w.get('year')}), {w.get('title')}"


def ref_text(works: dict, funcs: dict, name: str, e: dict) -> list[str]:
    if e["kind"] == "same-as":
        return [f"Same method as `{e['of']}`."]
    out = []
    for r in e.get("refs", []):
        w = works[r["work"]]
        state = {"direct": "read directly", "via": f"read via {r.get('via')}", "none": "not read"}[r["read"]]
        out.append(f"{short(w)}, {r.get('locator')} ({r['role']}; {state}).")
    if not out:
        out.append(f"Defined by this library ({e['kind']}); see the method section.")
    out.append(f"Method: `{e['method']}`.")
    return out


def bibtex(key: str, w: dict) -> str:
    typ = {"paper": "article", "book": "book", "report": "techreport", "web": "misc", "dataset": "misc",
           "standard": "misc", "code": "misc"}[w["kind"]]
    f = [f"  author = {{{' and '.join(w['authors'])}}}", f"  title = {{{w['title']}}}", f"  year = {{{w['year']}}}"]
    for k in ("container", "volume", "issue", "pages", "publisher", "edition", "doi", "url"):
        if k in w:
            name = "journal" if k == "container" and typ == "article" else {"container": "howpublished", "issue": "number"}.get(k, k)
            f.append(f"  {name} = {{{w[k]}}}")
    return f"@{typ}{{{key},\n" + ",\n".join(f) + "\n}\n"


def uses(funcs: dict) -> dict:
    u = {}
    for name, e in funcs.items():
        for r in e.get("refs", []):
            u.setdefault(r["work"], []).append((name, r))
    return u


def counts(funcs, gaps, public):
    done = sum(1 for n in public if (e := entry_for(funcs, n)) and is_complete(funcs, n, e) and n not in gaps)
    return done, len(public)


def outputs(root, works, funcs, gaps, public) -> dict:
    out = {}
    out["docs/bibliography/works.bib"] = "\n".join(starmap(bibtex, works.items()))
    u = uses(funcs)
    md = ["# Bibliography", "",
          "Each work, the functions that use it and what was read. Made by `tools/bibliography.py --write`.", ""]
    for k, w in works.items():
        md += [f"## {k}", "", short(w) + (f". {w['url']}" if "url" in w else ""), "", f"Checked: {w['checked']}.", ""]
        for name, r in u.get(k, []):
            state = {"direct": "read directly", "via": f"read via {r.get('via')}", "none": "nobody read it"}[r["read"]]
            md.append(f"- `{name}`: {r.get('locator')}, {r['role']}, {state}.")
        if not u.get(k):
            md.append("- No function uses this work.")
        md.append("")
    out["docs/pages/bibliography.md"] = "\n".join(md)
    # rustdoc
    for mod in MODULES:
        if (root / "src" / f"{mod}.rs").is_file():
            out[f"src/{mod}.rs"] = rustdoc(root, mod, works, funcs)
    # functions page
    page = root / "docs/pages/functions.md"
    if page.is_file():
        out["docs/pages/functions.md"] = functions_page(page.read_text(), works, funcs)
    done, total = counts(funcs, gaps, public)
    line = (f"{START}\nSources: {done} of {total} public functions name a source and a method that were checked. "
            f"See [the bibliography](docs/pages/bibliography.md).\n{END}")
    readme = (root / "README.md").read_text()
    if START in readme:
        readme = re.sub(re.escape(START) + ".*?" + re.escape(END), lambda _: line, readme, flags=re.DOTALL)
    else:
        readme = readme.rstrip("\n") + "\n\n" + line + "\n"
    out["README.md"] = readme
    return out


def strip_references(lines: list[str]) -> list[str]:
    """Remove old `# References` sections."""
    cleaned, i = [], 0
    while i < len(lines):
        if lines[i].strip() != "/// # References":
            cleaned.append(lines[i])
            i += 1
            continue
        i += 1
        while i < len(lines) and lines[i].strip().startswith("///") and not lines[i].strip().startswith("/// #"):
            i += 1
        ends_in_heading = i < len(lines) and lines[i].strip().startswith("/// #")
        if not ends_in_heading and cleaned and cleaned[-1].strip() == "///":
            cleaned.pop()
    return cleaned


def fn_names(lines: list[str]):
    """Yield (index, indent, name) for each public function line."""
    owner = None
    for idx, line in enumerate(lines):
        m = re.match(r"impl(?:<[^>]*>)?\s+(\w+)(?:<[^>]*>)?\s*\{", line)
        if m:
            owner = m[1]
        elif re.match(r"(impl|mod|pub enum|pub struct)\b", line):
            owner = None
        m = re.match(r"(    )?pub (?:const )?fn (\w+)", line)
        if not m:
            continue
        if m[1] and owner:
            yield idx, m[1], f"{owner}::{m[2]}"
        elif not m[1]:
            yield idx, "", m[2]


def insert_point(lines: list[str], idx: int):
    """Return (doc start, attribute start, insert line) for the function at idx, or None without docs."""
    j = idx
    while j > 0 and lines[j - 1].lstrip().startswith("#["):
        j -= 1
    k = j
    while k > 0 and lines[k - 1].lstrip().startswith("///"):
        k -= 1
    if k == j:
        return None
    at = next((b for b in range(k, j) if lines[b].strip() == "/// # Examples"), j)
    return k, j, at


def rustdoc(root: Path, mod: str, works: dict, funcs: dict) -> str:
    lines = strip_references((root / "src" / f"{mod}.rs").read_text().splitlines())
    inserts = {}
    for idx, indent, name in fn_names(lines):
        e = entry_for(funcs, name)
        pt = insert_point(lines, idx) if e is not None else None
        if e is None or pt is None:
            continue
        _, j, at = pt
        text = [f"{indent}///", f"{indent}/// # References", f"{indent}///"] + [f"{indent}/// {t}" for t in ref_text(works, funcs, name, e)]
        inserts[at] = text if at == j else [*text[1:], f"{indent}///"]
    out = []
    for idx, line in enumerate(lines):
        out += inserts.get(idx, [])
        out.append(line)
    return "\n".join(out) + "\n"


def functions_page(text: str, works: dict, funcs: dict) -> str:
    cut = text.find("\n---\n**[justanyone")
    foot = "" if cut < 0 else text[cut + 1:]
    text = text if cut < 0 else text[:cut]
    parts = re.split(r"(?m)^(?=## )", text)
    out = []
    for p in parts:
        m = re.match(r"## (.*)\n", p)
        if m:
            p = re.sub(r"(?m)^- Sources:.*\n", "", p).rstrip("\n")
            names = re.findall(r"`([^`]+)`", m[1])
            srcs = []
            for n in names:
                e = entry_for(funcs, n)
                if e is not None and e["kind"] == "same-as":
                    e = entry_for(funcs, e["of"])
                if e is None:
                    continue
                ws = sorted({works[r["work"]]["title"] + f" ({r['locator']})" for r in e.get("refs", [])})
                page = e["method"].split("/", 2)[2]
                text_ = f"{'; '.join(ws) or 'defined by this library'}; method: [{page}](../methods/{page})"
                if text_ not in srcs:
                    srcs.append(text_)
            if srcs:
                p += "\n- Sources: " + " | ".join(srcs) + "\n\n"
            else:
                p += "\n\n"
        out.append(p)
    return "".join(out).rstrip("\n") + "\n" + ("\n" + foot if foot else "")


def main(argv: list[str]) -> int:
    root = Path()
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1])
    if "--write" in argv:
        works, funcs, gaps, _first = load(root)
        for path, text in outputs(root, works, funcs, gaps, public_functions(root)).items():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text(text)
        return 0
    errs = check(root)
    for e in errs:
        print(e)
    if errs:
        print(f"bibliography: {len(errs)} fault(s)")
        return 1
    print("bibliography: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
