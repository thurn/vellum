"""The layout of the lists of disagreements with an oracle."""

import json
import subprocess
import sys
from pathlib import Path

from vellum_tools import efficiency_merge, oracle_lists

ENTRY = {
    "oracle": "xmage",
    "card": "Amber Prison",
    "scenario": "Amber Prison untapping frees target on the next untap step, and then some",
    "cr": 'CR 502.3 (https://yawgatog.com/resources/magic-rules/#R5023): "Third, the active'
    ' player determines which permanents they control will untap."  Two  spaces.',
    "code": "Mage/src/main/java/mage/abilities/effects/common/"
    "DontUntapAsLongAsSourceTappedEffect.java#applies",
    "reason": 'It says "drop" ' * 20 + "– and ends.",
}


def test_a_written_entry_fits_80_columns_and_reads_back_whole(tmp_path: Path) -> None:
    path = tmp_path / "list.json"
    oracle_lists.write(path, [ENTRY, {**ENTRY, "reason": "short"}])
    written = path.read_text(encoding="utf-8")
    assert max(map(len, written.splitlines())) <= oracle_lists.WIDTH
    assert oracle_lists.entries(path) == [ENTRY, {**ENTRY, "reason": "short"}]
    assert '"reason": "short"' in written
    oracle_lists.write(path, oracle_lists.entries(path))
    assert path.read_text(encoding="utf-8") == written


def test_an_entry_on_long_lines_is_read_too(tmp_path: Path) -> None:
    path = tmp_path / "list.json"
    path.write_text(json.dumps([ENTRY]), encoding="utf-8")
    assert oracle_lists.entries(path) == [ENTRY]


def test_a_merge_keeps_a_removal_from_a_side_with_the_old_layout(
    tmp_path: Path,
) -> None:
    second, third = {**ENTRY, "scenario": "second"}, {**ENTRY, "scenario": "third"}
    base, ours, theirs = (tmp_path / name for name in ("base", "ours", "theirs"))
    base.write_text(json.dumps([ENTRY, second]), encoding="utf-8")
    oracle_lists.write(ours, [ENTRY, second, third])
    theirs.write_text(json.dumps([second]), encoding="utf-8")
    # As git runs it: the file alone, outside the package.
    done = subprocess.run(
        [sys.executable, efficiency_merge.__file__, base, ours, theirs]
        + ["data/oracle-unconfirmed.json"],
        check=False,
    )
    assert done.returncode == 0
    assert ours.read_text(encoding="utf-8") == oracle_lists.text([second, third])
