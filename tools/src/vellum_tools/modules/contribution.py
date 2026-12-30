"""Check fork pull request scope and adopt the revision a maintainer approved."""

from __future__ import annotations

import io
import json
import re
import subprocess
import tarfile
import tempfile
import tomllib
from collections.abc import Callable
from pathlib import Path
from urllib.parse import quote

from .. import git_changes
from . import graph, manifest, sync

Git = Callable[..., bytes]
Api = Callable[..., bytes]
SHA: re.Pattern[str] = re.compile(r"[0-9a-f]{40}")
ORIGIN: re.Pattern[str] = re.compile(
    r"(?:https://github\.com/|git@github\.com:|ssh://git@github\.com/)"
    r"([\w.-]+/[\w.-]+?)(?:\.git)?/?",
    re.ASCII,
)


def changed(root: Path, base: str, head: str, git: Git) -> set[str]:
    raw = git(root, "diff", "--raw", "--no-renames", "-z", base, head, "--")
    fields = raw.decode().split("\0")
    for record, path in zip(fields[::2], fields[1::2]):
        modes = record.split()[:2]
        if any(
            mode.lstrip(":") not in {"000000", "100644", "100755"} for mode in modes
        ):
            raise ValueError(f"{path}: contribution must use regular files")
        if Path(path).name.casefold() == ".gitattributes":
            raise ValueError(f"{path}: contribution cannot change Git attributes")
    return set(fields[1::2])


def scope(root: Path, paths: set[str], generated: set[str]) -> str:
    modules = {
        pieces[1]
        for path in paths
        if (pieces := path.split("/"))[0] == "modules"
        and len(pieces) >= 3
        and pieces[1] != "registry"
    }
    if len(modules) != 1:
        raise ValueError("a contribution must change exactly one module")
    (module_id,) = modules
    manifest.validate_id(module_id, root)
    for path in sorted(paths - generated - {"Cargo.lock"}):
        if not path.startswith(f"modules/{module_id}/"):
            raise ValueError(f"{path}: unrelated change outside modules/{module_id}/")
    return module_id


def verify(
    tree: Path, base: str, paths: set[str], read_base: Callable[[str], bytes]
) -> str:
    expected = sync.wanted(tree / "modules")
    generated = {path.relative_to(tree).as_posix() for path in expected}
    module_id = scope(tree, paths, generated)
    if not (tree / "modules" / module_id / "module.toml").is_file():
        raise ValueError(f"{module_id}: removing a module requires a core change")
    if stale := sync.changes(tree / "modules"):
        raise ValueError(f"stale generated registry: {', '.join(map(str, stale))}")
    if "Cargo.lock" in paths:
        old = tomllib.loads(read_base(f"{base}:Cargo.lock").decode())
        graph.check_lock(old, manifest.table(tree / "Cargo.lock"), module_id)
    return module_id


def pull_request_scope(root: Path, base: str, git: Git = git_changes.git) -> str | None:
    if not SHA.fullmatch(base):
        raise ValueError("pull request base must be a full commit ID")
    fork = git(root, "merge-base", base, "HEAD").decode().strip()
    paths = changed(root, fork, "HEAD", git)
    if not any(path.startswith("modules/") for path in paths):
        return None
    return verify(root, fork, paths, lambda ref: git(root, "show", ref))


def repository(root: Path, git: Git) -> str:
    origin = git(root, "remote", "get-url", "origin").decode().strip()
    if match := ORIGIN.fullmatch(origin):
        return match[1]
    raise ValueError(
        "origin must name the GitHub repository receiving the pull request"
    )


def github_api(*args: str) -> bytes:
    return subprocess.run(
        ["gh", "api", "--hostname", "github.com", *args],
        check=True,
        stdout=subprocess.PIPE,
    ).stdout


def require_approval(api: Api, repo: str, number: int, reviewed: str) -> None:
    endpoint = f"repos/{repo}/pulls/{number}/reviews"
    pages = json.loads(api("--paginate", "--slurp", endpoint))
    decisions = {}
    for page in pages:
        for review in page:
            if review["state"] in {"APPROVED", "CHANGES_REQUESTED", "DISMISSED"}:
                decisions[review["user"]["login"]] = review
    for reviewer, review in decisions.items():
        if review["state"] != "APPROVED" or review["commit_id"] != reviewed:
            continue
        user = quote(reviewer, safe="")
        permission = json.loads(api(f"repos/{repo}/collaborators/{user}/permission"))
        if permission["permission"] in {"admin", "maintain", "write"}:
            return
    raise ValueError(
        f"pull request #{number} has no maintainer approval for {reviewed}"
    )


def adopt(
    root: Path,
    number: int,
    reviewed: str,
    git: Git = git_changes.git,
    api: Api = github_api,
) -> str:
    if number < 1 or not SHA.fullmatch(reviewed):
        raise ValueError("give a pull request number and the full reviewed commit ID")
    if git(root, "status", "--porcelain", "--untracked-files=all"):
        raise ValueError("adoption requires a clean ticket checkout")
    repo = repository(root, git)
    require_approval(api, repo, number, reviewed)
    git(
        root,
        "fetch",
        "--no-tags",
        "--no-write-fetch-head",
        "--no-recurse-submodules",
        "origin",
        reviewed,
    )
    commit, *parents = (
        git(root, "rev-list", "--parents", "-n", "1", reviewed).decode().split()
    )
    if commit != reviewed or len(parents) != 1:
        raise ValueError("adoption requires one reviewed, non-merge commit")
    (parent,) = parents
    git(root, "merge-base", "--is-ancestor", parent, "HEAD")
    paths = changed(root, parent, reviewed, git)

    # Inspect Git objects as data before applying the commit. This runs neither
    # checkout hooks nor Cargo, even when the approved commit adds a build script.
    contents = git(root, "archive", reviewed, "Cargo.toml", "Cargo.lock", "modules")
    with tempfile.TemporaryDirectory(prefix="vellum-module-") as directory:
        snapshot = Path(directory)
        with tarfile.open(fileobj=io.BytesIO(contents)) as archive:
            archive.extractall(snapshot, filter="data")
        module_id = verify(snapshot, parent, paths, lambda ref: git(root, "show", ref))

    git(root, "merge-tree", "--write-tree", "HEAD", reviewed)
    git(root, "cherry-pick", "-x", reviewed)
    return (
        f"Adopted {module_id} from https://github.com/{repo}/pull/{number}.\n"
        f"After Ignite lands it, run just module adoption-link {reviewed} <landed-commit> "
        "for the link to give the reviewer."
    )


def adoption_link(
    root: Path, reviewed: str, landed: str, git: Git = git_changes.git
) -> str:
    if not SHA.fullmatch(reviewed) or not SHA.fullmatch(landed):
        raise ValueError("give the full reviewed and landed commit IDs")
    git(root, "merge-base", "--is-ancestor", landed, "refs/remotes/origin/staging")
    message = git(root, "show", "-s", "--format=%B", landed).decode()
    if f"(cherry picked from commit {reviewed})" not in message.splitlines():
        raise ValueError("landed commit does not record the reviewed commit")
    return f"Landed in https://github.com/{repository(root, git)}/commit/{landed}"
