from pathlib import Path

from vellum_tools import bounded_quantity


def write(root: Path, rel: str, text: str) -> None:
    (root / rel).parent.mkdir(parents=True, exist_ok=True)
    (root / rel).write_text(text)


RAW = "let life = obs.player(me).life().to_i64();\n"
SEARCH = "engine/crates/vellum_search/src"


def test_search_scores_read_numbers_through_the_bound(tmp_path: Path) -> None:
    # The bound itself, tests, comments, other crates and bounded reads pass.
    write(tmp_path, f"{SEARCH}/bounded.rs", RAW)
    write(tmp_path, f"{SEARCH}/expert/tests.rs", RAW)
    write(tmp_path, f"{SEARCH}/rollout/tests/huge.rs", RAW)
    write(tmp_path, "engine/crates/vellum_rules/src/life.rs", RAW)
    write(
        tmp_path,
        f"{SEARCH}/eval.rs",
        "let life = life().quantity_i64(); // not to_i64\n",
    )
    assert bounded_quantity.check(tmp_path) == []
    write(tmp_path, f"{SEARCH}/eval.rs", "\n" + RAW)
    write(
        tmp_path,
        f"{SEARCH}/expert/mod.rs",
        "let n = UnsignedNumber::to_i32_saturating(n);\n",
    )
    method, ufcs = bounded_quantity.check(tmp_path)
    assert method.startswith(f"{SEARCH}/eval.rs:2: ")
    assert ufcs.startswith(f"{SEARCH}/expert/mod.rs:1: ")
    assert "crate::bounded::Quantity" in method
