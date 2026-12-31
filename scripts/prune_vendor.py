#!/usr/bin/env python3
"""
Prunes `vendor/` for lean, deterministic offline compilation across all supported desktop targets:
- macOS Apple Silicon (`aarch64-apple-darwin`)
- Linux x86_64 & ARM64 (`x86_64-unknown-linux-gnu`, `aarch64-unknown-linux-gnu`)
- Windows 11 x86_64 & ARM64 (`x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`)

while preserving `Cargo.lock` compatibility (`--frozen`).

Pruning stages:
1. Compute the union of reachable crates and enabled features across all target triples; stub
   only truly unreachable crates (WASM, i686, GNU-Windows, Android, iOS, unused duplicate versions)
   to minimal `Cargo.toml` + empty declared target files (~1 KB each).
2. Feature-prune `windows`, `windows-sys`, and `winapi` source trees using the union of enabled
   features across all preserved targets.
3. Strip unreferenced non-build bloat directories (`tests`, `benches`, `examples`, `docs`,
   `testdata`, `fixtures`, `fuzz`, `.github`, etc.) from active crates, preserving any
   explicitly declared target paths, `build.rs` reads, or non-test `include_*!` references.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path

BLOAT_DIRS = {
    "tests",
    "test",
    "benches",
    "bench",
    "examples",
    "example",
    "docs",
    "doc",
    "testdata",
    "fixtures",
    "fuzz",
    ".github",
    ".gitlab",
    "ci",
    "screenshots",
    "artwork",
}

CFG_MOD_RE = re.compile(
    r'#\[cfg\(feature\s*=\s*"([^"]+)"\)\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?([A-Za-z0-9_]+)\s*;'
)
UNCOND_MOD_RE = re.compile(
    r'(?<!\])\n\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?([A-Za-z0-9_]+)\s*;'
)


def dir_size_bytes(path: Path) -> int:
    total = 0
    for root, _, files in os.walk(path):
        for f in files:
            try:
                total += os.path.getsize(os.path.join(root, f))
            except OSError:
                pass
    return total


def write_checksum(crate_dir: Path, package_checksum: str | None) -> None:
    checksum = crate_dir / ".cargo-checksum.json"
    payload: dict[str, object] = {"files": {}}
    if package_checksum:
        payload["package"] = package_checksum
    checksum.write_text(json.dumps(payload), encoding="utf-8")


def load_lockfile_checksums(lock_path: Path) -> dict[tuple[str, str], str]:
    data = tomllib.loads(lock_path.read_text(encoding="utf-8"))
    out: dict[tuple[str, str], str] = {}
    for pkg in data.get("package", []):
        name = pkg.get("name")
        ver = pkg.get("version")
        ck = pkg.get("checksum")
        if isinstance(name, str) and isinstance(ver, str) and isinstance(ck, str):
            out[(name, ver)] = ck
    return out


def read_crate_name_ver(crate_dir: Path) -> tuple[str, str] | None:
    manifest = crate_dir / "Cargo.toml"
    if not manifest.is_file():
        return None
    try:
        data = tomllib.loads(manifest.read_text(encoding="utf-8"))
        pkg = data.get("package", {})
        name = pkg.get("name")
        ver = pkg.get("version")
        if isinstance(name, str) and isinstance(ver, str):
            return (name, ver)
    except Exception:
        pass
    return None


def declared_target_paths(manifest_path: Path) -> set[str]:
    """Returns relative file paths explicitly referenced by Cargo.toml targets/build."""
    paths: set[str] = set()
    try:
        data = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
    except Exception:
        return paths

    pkg = data.get("package", {})
    build = pkg.get("build")
    if isinstance(build, str):
        paths.add(build.replace("\\", "/"))
    elif build is not False:
        if (manifest_path.parent / "build.rs").exists():
            paths.add("build.rs")

    lib = data.get("lib")
    if isinstance(lib, dict) and isinstance(lib.get("path"), str):
        paths.add(lib["path"].replace("\\", "/").lstrip("./"))
    elif (manifest_path.parent / "src" / "lib.rs").exists():
        paths.add("src/lib.rs")

    if (manifest_path.parent / "src" / "main.rs").exists():
        paths.add("src/main.rs")

    for section in ("bin", "example", "test", "bench"):
        entries = data.get(section)
        if isinstance(entries, list):
            for entry in entries:
                if not isinstance(entry, dict):
                    continue
                if isinstance(entry.get("path"), str):
                    paths.add(entry["path"].replace("\\", "/").lstrip("./"))
                elif section == "bin" and isinstance(entry.get("name"), str):
                    bname = entry["name"]
                    for cand in (f"src/bin/{bname}.rs", f"src/bin/{bname}/main.rs", "src/main.rs"):
                        if (manifest_path.parent / cand).exists():
                            paths.add(cand)
                            break

    return paths


def stub_unused_crate(crate_dir: Path, package_checksum: str | None) -> int:
    """Replaces an unused platform crate with Cargo.toml + empty target stubs."""
    before = dir_size_bytes(crate_dir)
    manifest_path = crate_dir / "Cargo.toml"
    if not manifest_path.exists():
        return 0

    targets = declared_target_paths(manifest_path)
    if not any(p.endswith("lib.rs") or p.endswith("main.rs") for p in targets):
        targets.add("src/lib.rs")

    for entry in list(crate_dir.iterdir()):
        if entry.name == "Cargo.toml":
            continue
        if entry.is_dir():
            shutil.rmtree(entry, ignore_errors=True)
        else:
            try:
                entry.unlink()
            except OSError:
                pass

    for rel in targets:
        stub_file = crate_dir / rel
        stub_file.parent.mkdir(parents=True, exist_ok=True)
        if rel.endswith("build.rs") or rel.endswith("main.rs"):
            stub_file.write_text("fn main() {}\n", encoding="utf-8")
        else:
            stub_file.write_text("", encoding="utf-8")

    write_checksum(crate_dir, package_checksum)
    after = dir_size_bytes(crate_dir)
    return max(0, before - after)


def prune_cfg_tree(root_dir: Path, enabled_features: set[str]) -> int:
    """Recursively prunes disabled `#[cfg(feature = "...")] mod ...;` files/dirs."""
    if not root_dir.exists():
        return 0
    saved = 0

    def walk(cur_dir: Path) -> None:
        nonlocal saved
        mod_rs = cur_dir / "mod.rs"
        if not mod_rs.exists():
            return
        text = mod_rs.read_text(encoding="utf-8", errors="ignore")

        gated: dict[str, set[str]] = {}
        for feat, mod_name in CFG_MOD_RE.findall(text):
            gated.setdefault(mod_name, set()).add(feat)

        # Find any unconditional or compound-cfg `mod foo;` declarations (never prune those)
        unconditional: set[str] = set()
        lines = text.splitlines()
        for idx, line in enumerate(lines):
            m = re.match(r"^\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(?:r#)?([A-Za-z0-9_]+)\s*;", line)
            if m:
                prev = lines[idx - 1].strip() if idx > 0 else ""
                combined = f"{prev}\n{line}" if prev.startswith("#[cfg(") else line
                if not CFG_MOD_RE.search(combined):
                    unconditional.add(m.group(1))

        for mod_name in unconditional:
            sub_dir = cur_dir / mod_name
            if sub_dir.is_dir():
                walk(sub_dir)

        for mod_name, feats in gated.items():
            if mod_name in unconditional:
                continue
            if feats & enabled_features:
                # Module is enabled; recurse if it's a directory
                sub_dir = cur_dir / mod_name
                if sub_dir.is_dir():
                    walk(sub_dir)
                continue

            # Module is disabled -> delete sub_dir or mod_name.rs
            sub_dir = cur_dir / mod_name
            sub_file = cur_dir / f"{mod_name}.rs"
            if sub_dir.is_dir():
                saved += dir_size_bytes(sub_dir)
                shutil.rmtree(sub_dir, ignore_errors=True)
            if sub_file.is_file():
                saved += sub_file.stat().st_size
                sub_file.unlink(missing_ok=True)

        # Also prune `impl.rs` inside enabled `windows` modules when `implement` feature is disabled
        impl_rs = cur_dir / "impl.rs"
        if impl_rs.is_file() and "implement" not in enabled_features:
            if 'feature = "implement"' in text and 'include!("impl.rs")' in text:
                saved += impl_rs.stat().st_size
                impl_rs.unlink(missing_ok=True)

    walk(root_dir)
    return saved


def crate_build_references_dir(crate_dir: Path, dir_name: str) -> bool:
    """Checks if build.rs or [lib]/[[bin]] in Cargo.toml (or non-test src/ include_*) uses `dir_name/`."""
    manifest_path = crate_dir / "Cargo.toml"
    if manifest_path.is_file():
        try:
            data = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
            lib = data.get("lib")
            if isinstance(lib, dict) and isinstance(lib.get("path"), str):
                if lib["path"].replace("\\", "/").startswith(f"{dir_name}/"):
                    return True
            bins = data.get("bin")
            if isinstance(bins, list):
                for b in bins:
                    if isinstance(b, dict) and isinstance(b.get("path"), str):
                        if b["path"].replace("\\", "/").startswith(f"{dir_name}/"):
                            return True
            build = data.get("package", {}).get("build")
            if isinstance(build, str) and build.replace("\\", "/").startswith(f"{dir_name}/"):
                return True
        except Exception:
            return True

    # Resolve custom build script path if declared in Cargo.toml
    build_rs = crate_dir / "build.rs"
    if manifest_path.is_file():
        try:
            b = tomllib.loads(manifest_path.read_text(encoding="utf-8")).get("package", {}).get("build")
            if isinstance(b, str):
                build_rs = crate_dir / b
        except Exception:
            pass

    # For `tests` / `benches` / `examples`, external dependency crates never compile their own tests/examples.
    # Only keep the entire directory if `build.rs` explicitly reads from it; individual `include_*!` files
    # referenced in `src/` are preserved separately by `src_included_paths`.
    if dir_name.lower() in {"tests", "test", "benches", "bench", "examples", "example", "testdata", "fixtures", "fuzz", ".github", ".gitlab", "ci", "screenshots", "artwork"}:
        if build_rs.is_file():
            content = build_rs.read_text(encoding="utf-8", errors="ignore")
            if f"{dir_name}/" in content or f"{dir_name}\\" in content or f'"{dir_name}"' in content:
                return True
        return False

    # For `docs`/`doc`, keep if `#![doc = include_str!("../doc/...")]` appears in `src/`.
    needles = (f"{dir_name}/", f"{dir_name}\\", f'"{dir_name}"')
    check_files: list[Path] = []
    if build_rs.is_file():
        check_files.append(build_rs)
    src_dir = crate_dir / "src"
    if src_dir.is_dir():
        for root, _, files in os.walk(src_dir):
            for f in files:
                if f.endswith(".rs"):
                    check_files.append(Path(root) / f)

    for fp in check_files:
        try:
            content = fp.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        if any(n in content for n in needles):
            return True
    return False


def declared_non_build_paths(manifest_path: Path) -> set[str]:
    """Returns explicit `path` entries in [[test]], [[bench]], [[example]]."""
    paths: set[str] = set()
    try:
        data = tomllib.loads(manifest_path.read_text(encoding="utf-8"))
    except Exception:
        return paths
    for section in ("example", "test", "bench"):
        entries = data.get(section)
        if isinstance(entries, list):
            for entry in entries:
                if isinstance(entry, dict) and isinstance(entry.get("path"), str):
                    paths.add(entry["path"].replace("\\", "/").lstrip("./"))
    return paths


SRC_INCLUDE_RE = re.compile(
    r'include(?:_bytes|_str)?!\s*\(\s*r#*"([^"]+)"#*\s*\)'
)


def doc_included_paths(crate_dir: Path) -> set[Path]:
    """Finds exact files inside `crate_dir` referenced by non-test `include_*!` in `src/`."""
    kept: set[Path] = set()
    src_dir = crate_dir / "src"
    if not src_dir.is_dir():
        return kept
    crate_resolved = crate_dir.resolve()
    for root, _, files in os.walk(src_dir):
        for f in files:
            if not f.endswith(".rs"):
                continue
            fp = Path(root) / f
            try:
                content = fp.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            # Stop scanning at `#[cfg(test)] mod` to avoid keeping test fixture corpora
            test_mod = re.search(r"#\[cfg\(test\)\]\s*(?:pub\s+)?mod\b", content)
            scan_text = content[: test_mod.start()] if test_mod else content
            for rel in SRC_INCLUDE_RE.findall(scan_text):
                if rel.startswith("/") or "$" in rel or "{" in rel:
                    continue
                target = (fp.parent / rel).resolve()
                try:
                    target.relative_to(crate_resolved)
                except ValueError:
                    continue
                if target.is_file():
                    kept.add(target)
    return kept


def prune_active_crate_bloat(crate_dir: Path, package_checksum: str | None) -> int:
    """Removes unreferenced non-build bloat dirs (`tests`, `benches`, `examples`, etc.)."""
    saved = 0
    changed = False
    manifest = crate_dir / "Cargo.toml"
    non_build_targets = declared_non_build_paths(manifest) if manifest.is_file() else set()
    preserved_files = doc_included_paths(crate_dir)

    for entry in list(crate_dir.iterdir()):
        if not entry.is_dir():
            continue
        if entry.name.lower() not in BLOAT_DIRS:
            continue
        if crate_build_references_dir(crate_dir, entry.name):
            continue
        prefix = f"{entry.name}/"
        entry_resolved = entry.resolve()
        # Preserve any exact files referenced by `#![doc = include_str!(...)]` inside this dir
        kept_blobs: list[tuple[Path, bytes]] = []
        for pf in preserved_files:
            try:
                pf.relative_to(entry_resolved)
                kept_blobs.append((pf, pf.read_bytes()))
            except (ValueError, OSError):
                pass
        saved += dir_size_bytes(entry)
        shutil.rmtree(entry, ignore_errors=True)
        for pf, blob in kept_blobs:
            pf.parent.mkdir(parents=True, exist_ok=True)
            pf.write_bytes(blob)
            saved = max(0, saved - len(blob))
        # Recreate 0-byte stubs for any explicitly declared test/bench/example path in Cargo.toml
        for rel in non_build_targets:
            if rel.startswith(prefix):
                stub = crate_dir / rel
                if not stub.exists():
                    stub.parent.mkdir(parents=True, exist_ok=True)
                    stub.write_text("fn main() {}\n", encoding="utf-8")
        changed = True

    if changed:
        write_checksum(crate_dir, package_checksum)
    return saved


DEFAULT_TARGETS = (
    "aarch64-apple-darwin",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
)


def main() -> int:
    parser = argparse.ArgumentParser(description="Prune vendored crates for lean offline builds.")
    parser.add_argument("--toolchain", default="+1.100.0", help="Cargo toolchain selector")
    parser.add_argument(
        "--targets",
        default=",".join(DEFAULT_TARGETS),
        help="Comma-separated list of target triples to preserve",
    )
    parser.add_argument("--vendor-dir", default="vendor", help="Vendor directory path")
    args = parser.parse_args()

    targets = [t.strip() for t in args.targets.split(",") if t.strip()]
    if not targets:
        print("ERROR: at least one target triple must be specified", file=sys.stderr)
        return 1

    repo_root = Path.cwd()
    vendor_root = (repo_root / args.vendor_dir).resolve()
    if not vendor_root.is_dir():
        print(f"ERROR: vendor directory not found: {vendor_root}", file=sys.stderr)
        return 1

    before_bytes = dir_size_bytes(vendor_root)
    print(f"Targets preserved  : {', '.join(targets)}")
    print(f"Initial vendor size: {before_bytes / 1024 / 1024:.2f} MB")

    lock_checksums = load_lockfile_checksums(repo_root / "Cargo.lock")
    all_vendor_dirs = sorted(p.resolve() for p in vendor_root.iterdir() if p.is_dir())

    # Repair/ensure every vendored crate has its Cargo.lock package checksum before cargo metadata
    for d in all_vendor_dirs:
        nv = read_crate_name_ver(d)
        ck = lock_checksums.get(nv) if nv else None
        ck_file = d / ".cargo-checksum.json"
        if ck and ck_file.is_file():
            try:
                cur = json.loads(ck_file.read_text(encoding="utf-8"))
                if cur.get("package") != ck:
                    cur["package"] = ck
                    ck_file.write_text(json.dumps(cur), encoding="utf-8")
            except Exception:
                write_checksum(d, ck)
        elif ck:
            write_checksum(d, ck)

    # Compute the union of reachable crates and enabled features across all target triples.
    active_dirs: dict[Path, tuple[str, str, set[str]]] = {}
    for target in targets:
        tree_cmd = ["cargo"]
        if args.toolchain:
            tree_cmd.append(args.toolchain)
        tree_cmd.extend(
            ["tree", "--workspace", "--target", target, "--prefix", "none", "--format", "{p}"]
        )
        tree_out = subprocess.check_output(tree_cmd, text=True)
        reachable_nv: set[tuple[str, str]] = set()
        for line in tree_out.splitlines():
            parts = line.strip().split()
            if len(parts) >= 2 and parts[1].startswith("v"):
                reachable_nv.add((parts[0], parts[1][1:]))

        cmd = ["cargo"]
        if args.toolchain:
            cmd.append(args.toolchain)
        cmd.extend(["metadata", "--filter-platform", target, "--format-version", "1"])
        raw = subprocess.check_output(cmd, text=True)
        meta = json.loads(raw)

        pkgs_by_id = {p["id"]: p for p in meta["packages"]}
        for node in meta["resolve"]["nodes"]:
            pkg = pkgs_by_id[node["id"]]
            if not pkg.get("source"):
                continue
            if (pkg["name"], pkg["version"]) not in reachable_nv:
                continue
            crate_dir = Path(pkg["manifest_path"]).resolve().parent
            try:
                crate_dir.relative_to(vendor_root)
            except ValueError:
                continue
            feats = set(node.get("features", []))
            if crate_dir in active_dirs:
                active_dirs[crate_dir][2].update(feats)
            else:
                active_dirs[crate_dir] = (pkg["name"], pkg["version"], feats)

    unused_dirs = [d for d in all_vendor_dirs if d not in active_dirs]

    # Stage 1: Stub unused platform crates
    saved_unused = 0
    for d in unused_dirs:
        nv = read_crate_name_ver(d)
        ck = lock_checksums.get(nv) if nv else None
        saved_unused += stub_unused_crate(d, ck)

    # Stage 2: Feature-prune windows / windows-sys / winapi
    saved_win = 0
    for d, (name, ver, feats) in active_dirs.items():
        ck = lock_checksums.get((name, ver))
        if name in ("windows", "windows-sys"):
            s = prune_cfg_tree(d / "src" / "Windows", feats)
            if s > 0:
                write_checksum(d, ck)
                saved_win += s
        elif name == "winapi":
            s = 0
            for sub in ("um", "shared", "ucrt", "vc", "km"):
                s += prune_cfg_tree(d / "src" / sub, feats)
            if s > 0:
                write_checksum(d, ck)
                saved_win += s

    # Stage 3: Remove unreferenced bloat dirs from active crates
    saved_bloat = 0
    for d, (name, ver, _feats) in active_dirs.items():
        ck = lock_checksums.get((name, ver))
        saved_bloat += prune_active_crate_bloat(d, ck)

    after_bytes = dir_size_bytes(vendor_root)
    print(f"Active crates kept : {len(active_dirs)} / {len(all_vendor_dirs)}")
    print(f"Unused crates stub : {len(unused_dirs)} (saved {saved_unused / 1024 / 1024:.2f} MB)")
    print(f"WinAPI cfg-pruned  : saved {saved_win / 1024 / 1024:.2f} MB")
    print(f"Active crate bloat : saved {saved_bloat / 1024 / 1024:.2f} MB")
    print(
        f"Final vendor size  : {after_bytes / 1024 / 1024:.2f} MB "
        f"(-{(1.0 - after_bytes / max(before_bytes, 1)) * 100.0:.1f}%)"
    )

    top = sorted(
        ((dir_size_bytes(d), d.name) for d in all_vendor_dirs),
        reverse=True,
    )[:15]
    print("\nTop 15 remaining vendored crates:")
    for sz, name in top:
        print(f"  {sz / 1024 / 1024:6.2f} MB  {name}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
