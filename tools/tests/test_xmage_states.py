"""The check of several permanents that share a name, in whatever order XMage holds them."""

import subprocess
from pathlib import Path
from types import SimpleNamespace
from typing import cast

import pytest
from vellum_tools import oracle_runner, oracles, system
from vellum_tools.card_facts import Json
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_states import state_assertion

WURM = "Phyrexian Wurm Token"


def state(
    name: str | None,
    index: int,
    keywords: str,
    on: tuple[int, str, int] | None = None,
    player: int = 0,
) -> Json:
    """The action that asserts the state of a 3/3 permanent, attached to `on`."""

    def ref(seat: int, name: str | None, index: int) -> Json:
        return {"zone": "Battlefield", "player": seat, "name": name, "index": index}

    return {
        "action": "Assert",
        "assertion": {
            "assert": "PermanentState",
            "object": ref(player, name, index),
            "state": {
                "colors": ["Black"],
                "types": ["ARTIFACT", "CREATURE"],
                "subtypes": ["Wurm"],
                "all_creature_types": False,
                "keywords": [keywords],
                "damage": 2,
                "attached_to": ref(*on) if on else None,
                "pt": [3, 3],
            },
        },
    }


def exported(actions: list[Json]) -> list[str]:
    """The check that each state assertion of `actions` becomes, without the empty ones."""
    codes: list[str] = []
    for index, action in enumerate(actions):
        if cast(Json, action.get("assertion", {})).get("assert") != "PermanentState":
            continue
        fake = SimpleNamespace(
            actions=actions, index=index, player=lambda seat: f"player{'AB'[seat]}"
        )
        code = state_assertion(
            cast(Exporter, fake), cast(Json, actions[index]["assertion"])
        )
        if code is not None:
            codes.append(code)
    return codes


def test_permanents_that_share_a_name_are_checked_in_one_call() -> None:
    # Wurmcoil Larva's two Wurms differ only in a keyword. The Aura of the other player is
    # asserted after other facts, and must be on the Wurm that has lifelink.
    life: Json = {"action": "Assert", "assertion": {"assert": "Life"}}
    codes = exported(
        [
            state("Bear", 0, "TRAMPLE"),
            state(WURM, 0, "DEATHTOUCH"),
            state(WURM, 1, "LIFELINK"),
            life,
            state("Pacifism", 0, "FLASH", on=(0, WURM, 1), player=1),
        ]
    )
    same = '"Black", "ARTIFACT|CREATURE", "Wurm"'
    assert codes == [
        "assertPermanentState((mage.game.permanent.Permanent) "
        f'snapshotObject(playerA, Zone.BATTLEFIELD, "Bear", 0), {same}, "TRAMPLE", '
        "false, 2, null, 3, 3)",
        "assertPermanentStates("
        f'new ExpectedPermanent(playerA, "{WURM}", 0, -1, {same}, "DEATHTOUCH", '
        "false, 2, null, 3, 3), "
        f'new ExpectedPermanent(playerA, "{WURM}", 1, -1, {same}, "LIFELINK", '
        "false, 2, null, 3, 3), "
        f'new ExpectedPermanent(playerB, "Pacifism", 0, 1, {same}, "FLASH", '
        "false, 2, null, 3, 3))",
    ]


@pytest.mark.parametrize(
    "actions",
    [
        # One of several, which the scenario picks by its index.
        [state(WURM, 1, "LIFELINK")],
        # The same name, but another player's.
        [state(WURM, 0, "LIFELINK"), state(WURM, 0, "DEATHTOUCH", player=1)],
        # The same permanent at two positions.
        [
            state(WURM, 0, "LIFELINK"),
            {"action": "Resolve"},
            state(WURM, 0, "DEATHTOUCH"),
        ],
    ],
)
def test_a_permanent_alone_with_its_name_is_looked_up_by_index(
    actions: list[Json],
) -> None:
    codes = exported(actions)
    assert codes and all(c.startswith("assertPermanentState(") for c in codes)


# Each case gives the expected and the actual permanents as `state` or `state@host`, where the
# host is a place in the same list, and whether they pair up.
REACH, LIFELINK = "Hydra 3/3 REACH", "Hydra 3/3 LIFELINK"
CASES: list[tuple[list[str], list[str], bool]] = [
    ([REACH, LIFELINK], [REACH, LIFELINK], True),
    ([REACH, LIFELINK], [LIFELINK, REACH], True),
    # A missing, an extra, a duplicated and a mismatched state.
    ([REACH, LIFELINK], [LIFELINK], False),
    ([REACH, LIFELINK], [LIFELINK, REACH, REACH], False),
    ([REACH, LIFELINK], [LIFELINK, LIFELINK], False),
    ([REACH, LIFELINK], [REACH, REACH], False),
    ([REACH, LIFELINK], [LIFELINK, "Hydra 2/2 REACH"], False),
    # An Aura follows the token it is on, before or after it in the list.
    ([REACH, LIFELINK, "Aura@1"], [LIFELINK, REACH, "Aura@0"], True),
    (["Aura@2", REACH, LIFELINK], ["Aura@1", LIFELINK, REACH], True),
    ([REACH, LIFELINK, "Aura@1"], [LIFELINK, REACH, "Aura@1"], False),
    ([REACH, LIFELINK, "Aura@1"], [LIFELINK, REACH, "Aura"], False),
    # Two Auras on one of two identical tokens are not one Aura on each.
    ([REACH, REACH, "Aura@0", "Aura@0"], [REACH, REACH, "Aura@1", "Aura@1"], True),
    ([REACH, REACH, "Aura@0", "Aura@0"], [REACH, REACH, "Aura@0", "Aura@1"], False),
    # A crowd of identical tokens is not tried in every order.
    ([REACH] * 30 + [LIFELINK], [REACH] * 31, False),
]

MAIN = """\
package org.mage.test.vellum;

import java.util.Arrays;
import java.util.List;

public class Main {
    public static void main(String[] args) {
        for (int i = 0; i < args.length; i += 2) {
            List<String> actual = Arrays.asList(args[i + 1].split(";"));
            List<Integer> places = new java.util.ArrayList<>();
            actual.forEach(a -> places.add(places.size()));
            List<String> expected = Arrays.asList(args[i].split(";"));
            int[] found = SnapshotMatcher.match(expected, places,
                    (e, a) -> e.split("@")[0].equals(actual.get(a).split("@")[0]),
                    expected.stream().mapToInt(Main::host).toArray(),
                    a -> a, a -> host(actual.get(a)));
            System.out.println(found == null ? "false"
                    : String.valueOf(Arrays.stream(found).distinct().count() == expected.size()));
        }
    }

    private static int host(String state) {
        return state.contains("@") ? Integer.parseInt(state.split("@")[1]) : -1;
    }
}
"""


def test_every_state_is_paired_with_its_own_permanent_in_any_order(
    tmp_path: Path,
) -> None:
    # XMage creates Polukranos Reborn's two Hydras in the order of a hash map, so a run of the
    # real scenario shows only one of the orders. This runs the harness's matcher on both.
    try:
        java = oracles.java_home() / "bin"
    except oracles.StepFailed as missing:
        raise pytest.skip.Exception(str(missing)) from missing
    main = tmp_path / "Main.java"
    main.write_text(MAIN)
    sources = [str(main), str(oracle_runner.SNAPSHOT_MATCHER_SRC)]
    subprocess.run(
        [system.exe(java / "javac"), "-d", str(tmp_path), *sources], check=True
    )
    args = [";".join(side) for case in CASES for side in case[:2]]
    done = subprocess.run(
        [
            system.exe(java / "java"),
            "-cp",
            str(tmp_path),
            "org.mage.test.vellum.Main",
            *args,
        ],
        check=True,
        capture_output=True,
        text=True,
    )
    assert done.stdout.split() == [str(paired).lower() for *_, paired in CASES]
