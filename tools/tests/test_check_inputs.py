"""The check-inputs rule against small Rust files."""

from __future__ import annotations

import hashlib
import json
from pathlib import Path

import pytest

from vellum_tools import check_inputs
from vellum_tools.ignite import python as python_checks


def run(
    tmp_path: Path, files: dict[str, str], extra: list[str] | None = None
) -> list[str]:
    tracked = [*files, *(extra or [])]
    for path, text in files.items():
        (tmp_path / path).parent.mkdir(parents=True, exist_ok=True)
        (tmp_path / path).write_text(text)
    return [
        line.split(": read it")[0] for line in check_inputs.check(tmp_path, tracked)
    ]


def test_a_test_that_opens_the_checkout_through_cargo_manifest_dir_is_reported(
    tmp_path: Path,
) -> None:
    found = run(
        tmp_path,
        {
            "engine/crates/a/Cargo.toml": "",
            "engine/crates/a/tests/reads.rs": "\n".join(
                [
                    "fn root() -> PathBuf {",
                    '    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")',
                    "}",
                    "fn text() { std::fs::read_to_string(root().join(x)); }",
                    "",
                ]
            ),
        },
    )
    assert found == [
        "engine/crates/a/tests/reads.rs:2: opens the checkout through CARGO_MANIFEST_DIR"
    ]


def test_a_repository_literal_in_a_raw_read_is_reported_but_not_in_other_statements(
    tmp_path: Path,
) -> None:
    found = run(
        tmp_path,
        {
            "engine/crates/a/Cargo.toml": "",
            "engine/crates/a/tests/reads.rs": "\n".join(
                [
                    'let a = fs::read_to_string(root().join("data/x.json"));',
                    'let name = "data/x.json";',
                    "let b = 1;",
                    "let c = 2;",
                    "let d = 3;",
                    'let e = fs::read_to_string(dir.join("scratch.json"));',
                    "",
                ]
            ),
        },
        ["data/x.json"],
    )
    assert found == ["engine/crates/a/tests/reads.rs:1: reads data/x.json"]


def test_a_read_through_the_helper_is_not_reported(tmp_path: Path) -> None:
    found = run(
        tmp_path,
        {
            "engine/crates/a/Cargo.toml": "",
            "engine/crates/a/tests/reads.rs": "\n".join(
                [
                    'let a = vellum_test_files::read_to_string("data/x.json");',
                    'let b = ignite_core::test_files::read("data/x.json");',
                    "",
                ]
            ),
        },
        ["data/x.json"],
    )
    assert found == []


def test_code_outside_tests_and_build_scripts_is_not_read(tmp_path: Path) -> None:
    found = run(
        tmp_path,
        {
            "engine/crates/a/Cargo.toml": "",
            "engine/crates/a/src/lib.rs": "\n".join(
                [
                    'fn dev() { fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR"))); }',
                    "#[cfg(test)]",
                    "mod tests {",
                    '    fn t() { fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR"))); }',
                    "}",
                    "",
                ]
            ),
            "engine/crates/a/build.rs": 'fn main() { fs::read_to_string(env!("CARGO_MANIFEST_DIR")); }\n',
        },
    )
    # Only the line in the test module is reported.
    assert found == [
        "engine/crates/a/src/lib.rs:4: opens the checkout through CARGO_MANIFEST_DIR"
    ]


def test_an_env_remove_of_the_variable_is_not_a_read(tmp_path: Path) -> None:
    found = run(
        tmp_path,
        {
            "engine/crates/a/Cargo.toml": "",
            "engine/crates/a/tests/run.rs": "\n".join(
                [
                    'cmd.env_remove("CARGO_MANIFEST_DIR");',
                    "fs::read_to_string(dir.join(name));",
                    "",
                ]
            ),
        },
    )
    assert found == []


def test_ignite_literals_are_not_matched_but_its_manifest_dir_reads_are(
    tmp_path: Path,
) -> None:
    found = run(
        tmp_path,
        {
            "ignite/crates/a/Cargo.toml": "",
            "ignite/crates/a/tests/reads.rs": "\n".join(
                [
                    '    fs::write(dir.join("ignite.toml"), "");',
                    '    let t = fs::read_to_string(dir.join("ignite.toml"));',
                    'let r = Path::new(env!("CARGO_MANIFEST_DIR"));',
                    "",
                ]
            ),
        },
        ["ignite.toml"],
    )
    assert found == [
        "ignite/crates/a/tests/reads.rs:3: opens the checkout through CARGO_MANIFEST_DIR"
    ]


@pytest.mark.parametrize("stage", ["candidate", "legacy"])
def test_interface_rows_preserve_card_inputs_and_variant_allowances(
    stage: str,
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    from vellum_tools.ignite import client

    directory = tmp_path / "data/client/profiles"
    directory.mkdir(parents=True)
    conditions = []
    for profile, width in [("landscape", 800), ("phone", 375), ("desktop", 1440)]:
        matrix = {"usual_window": 0, "windows": [[width, 900, 1]]}
        (directory / f"{profile}.json").write_text(
            json.dumps({"name": profile, "test_matrix": matrix})
        )
        conditions.append([profile, None, None, False, None])

    recording = "counterspell/example"
    base = f"{recording}/you/1440x900"
    screen = "screen/you/1440x900"
    names = [base, screen, *(f"{base}/{v}" for v in client.INTERFACE_VARIANTS)]
    faults = {f"client:{base}/japanese": {"reachable": 2}}
    card = "engine/cards/cards_1993/lea/counterspell.rs"
    monkeypatch.setattr(client.paths, "REPO", tmp_path)
    monkeypatch.setattr(client, "DEBUG", tmp_path)
    monkeypatch.setattr(client, "build", lambda **kwargs: 0)
    monkeypatch.setattr(
        client.pack, "interface_manifest", lambda _: f"{recording}\t0\t2\n"
    )
    monkeypatch.setattr(client, "test_names", lambda: names)
    monkeypatch.setattr(client, "card_names", lambda: {"Counterspell": card})
    monkeypatch.setattr(client, "fixture_deck_cards", lambda names: {})
    monkeypatch.setattr(client, "load_test_faults", lambda: faults)
    monkeypatch.delenv("IGNITE_PROGRAMS", raising=False)
    monkeypatch.delenv("IGNITE_STAGE_HISTORY", raising=False)

    assert client.main(["client-interface", "list", "--stage", stage]) == 0
    expected = []
    for name in names:
        layout = {"name": "desktop", "test_matrix": {"usual_window": 0}}
        data = [faults.get(f"client:{name}"), "desktop", layout, conditions]
        payload = json.dumps(data, sort_keys=True, separators=(",", ":")).encode()
        row: dict[str, object] = {"check": f"client-interface:{name}"}
        if name != screen or stage == "candidate":
            row["inputs"] = [card] if name != screen else []
        row["digest"] = hashlib.sha256(payload).hexdigest()
        if stage == "candidate":
            row["candidate_required"] = True
        expected.append(row)
    assert [
        json.loads(line) for line in capsys.readouterr().out.splitlines()
    ] == expected


def test_pytest_leaves_card_readers_to_candidate_verification(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    audit = "tools/tests/test_card_files_audit.py"
    sample = "tools/tests/test_phase_sample.py"
    fixture = "tools/tests/test_fixture.py"
    translator = "tools/src/vellum_tools/phase_draft/bridge.py"
    card = "engine/cards/cards_1993/lea/counterspell.rs"
    vocabulary = "engine/crates/vellum_card/src/characteristics.rs"
    allowlist = "data/card-text-allowlist.json"
    gaps = "data/oracle-exporter-gaps.json"
    for file in (audit, sample, fixture, translator, card, vocabulary, allowlist, gaps):
        target = tmp_path / file
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text("")
    sample_inputs = [card, vocabulary, allowlist, gaps, translator]
    python_checks.write_record(tmp_path, {sample: sample_inputs})
    monkeypatch.setattr(
        python_checks,
        "collect",
        lambda project, _: (
            [
                f"{file.removeprefix('tools/')}::test_it"
                for file in (audit, sample, fixture)
            ]
            if project.folder == "tools"
            else []
        ),
    )

    for stage in ("author", "candidate", "legacy", "nightly"):
        listed = {
            row["check"]: row["inputs"]
            for row in python_checks.list_checks("pytest", tmp_path, stage)
        }
        assert listed[f"pytest:{audit}::test_it"] == ["engine/cards", audit]
        assert listed[f"pytest:{sample}::pytest-reads"] == sorted(
            [sample, *sample_inputs]
        )

    monkeypatch.delenv("IGNITE_STAGE_HISTORY", raising=False)
    gate = python_checks.list_checks("pytest", tmp_path, "gate")
    assert {row["check"] for row in gate} == {
        f"pytest:{fixture}::test_it",
        f"pytest:{fixture}::pytest-reads",
    }

    history = tmp_path / "history.json"
    monkeypatch.setenv("IGNITE_STAGE_HISTORY", str(history))
    required = f"pytest:{sample}::test_it"
    for edit in (fixture, translator, "engine/crates/vellum_card_text/src/lib.rs"):
        history.write_text(
            json.dumps({"changed_paths": [card, vocabulary, allowlist, edit]})
        )
        assert {
            row["check"]: row["inputs"]
            for row in python_checks.list_checks("pytest", tmp_path, "gate")
        } == {
            f"pytest:{file}::{name}": inputs
            for file, inputs in (
                (sample, sorted([sample, *sample_inputs])),
                (fixture, [fixture]),
            )
            for name in ("test_it", "pytest-reads")
        }
    history.write_text(
        json.dumps({"changed_paths": [card, allowlist], "required": [required]})
    )
    assert required in {
        row["check"] for row in python_checks.list_checks("pytest", tmp_path, "gate")
    }

    def unexpected_collect(*_args: object) -> list[str]:
        pytest.fail("A card and allowlist gate must skip pytest collection")

    monkeypatch.setattr(python_checks, "collect", unexpected_collect)
    for edits in (
        [card],
        [vocabulary],
        [allowlist],
        [gaps],
        [card, vocabulary, allowlist, gaps],
    ):
        history.write_text(json.dumps({"changed_paths": edits}))
        assert python_checks.list_checks("pytest", tmp_path, "gate") == []


def test_compiling_products_in_cloud_gates_declare_warm_gb() -> None:
    """Cloud containers start without growth samples and fall back to a share of the tree ceiling.

    A compiling product used by a gate or candidate family that runs in cloud containers must
    declare `warm_gb` so concurrent builds do not serialize on `disk-space`.
    """
    import tomllib

    repo = Path(__file__).resolve().parents[2]
    with (repo / "ignite.toml").open("rb") as f:
        config = tomllib.load(f)
    skips: set[str] = set(config.get("pool", {}).get("cloud", {}).get("skips", {}))

    products: dict[str, dict[str, object]] = {}
    families: dict[str, dict[str, object]] = {}
    for manifest in sorted((repo / "ignite/checks").glob("*.toml")):
        with manifest.open("rb") as f:
            data = tomllib.load(f)
        products.update(data.get("product", {}))
        families.update(data.get("family", {}))

    def runs_in_cloud(name: str, family: dict[str, object]) -> bool:
        if name in skips:
            return False
        platforms = family.get("platforms")
        if platforms is None:
            return True
        if isinstance(platforms, list):
            return "linux" in platforms
        if isinstance(platforms, dict) and "any_of" in platforms:
            return "linux" in platforms["any_of"]
        return True

    def needs_product(family: dict[str, object], name: str) -> bool:
        needs = family.get("needs")
        return isinstance(needs, list) and name in needs

    missing: list[str] = []
    for pname, product in sorted(products.items()):
        if not product.get("compiles"):
            continue
        cloud_users = [
            fname
            for fname, family in sorted(families.items())
            if family.get("stage") in {"gate", "candidate"}
            and needs_product(family, pname)
            and runs_in_cloud(fname, family)
        ]
        if cloud_users and product.get("warm_gb") is None:
            missing.append(f"{pname} (used by {', '.join(cloud_users)})")

    assert missing == [], (
        "compiling products used in cloud gate/candidate families must declare warm_gb: "
        + "; ".join(missing)
    )


def test_every_check_input_that_names_one_path_exists() -> None:
    """Ignite refuses a check whose family or product names a missing path, so a scheduled
    sweep of that family runs again and again without a result. Entries with wildcards are
    left to `ignite manifest lint`.
    """
    import tomllib

    repo = Path(__file__).resolve().parents[2]
    missing: list[str] = []
    for manifest in sorted((repo / "ignite/checks").glob("*.toml")):
        with manifest.open("rb") as f:
            data = tomllib.load(f)
        for table in ("family", "product"):
            for name, entry in data.get(table, {}).items():
                for pattern in entry.get("inputs", []):
                    path = pattern.removesuffix("/**")
                    # `crate:`, `crate-lib:` and `crate-closure` name packages, not paths.
                    if pattern.startswith("crate") or any(c in path for c in "*?[{"):
                        continue
                    if not (repo / path).exists():
                        missing.append(f"{table}.{name}: {pattern}")
    assert missing == []
