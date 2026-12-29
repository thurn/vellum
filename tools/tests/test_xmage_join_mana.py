"""How the mana that several players pay together is divided among them for XMage."""

from types import SimpleNamespace
from typing import Any, cast

from vellum_tools.card_facts import Json
from vellum_tools.xmage import Exporter
from vellum_tools.xmage_join_mana import answer, resolving, share
from vellum_tools.xmage_trace import Position

AGLOW: Json = {"name": "Minds Aglow"}


def position(purpose: str, taps: list[str], amounts: list[int]) -> Position:
    mana: list[Json] = []
    for tap, amount in zip(taps, amounts):
        made: Json = {"source": tap, "amount": amount}
        mana.append(made)
    return Position(
        turn=2,
        step="PrecombatMain",
        decider=1,
        kind="Mode",
        purpose=purpose,
        stack=[AGLOW],
        flips=[],
        taps=taps,
        forced=[],
        flashback=[],
        face_down=[],
        creatures=[],
        mana=mana,
    )


def exporter(actions: list[dict[str, object]], trace: list[Position]) -> Exporter:
    lines: list[str] = []
    floated: list[tuple[str, list[str]]] = []
    return cast(
        Exporter,
        SimpleNamespace(
            cards=SimpleNamespace(
                instruction=lambda _, kind: {} if kind == "JoinMana" else None
            ),
            actions=actions,
            trace=trace,
            index=0,
            names=["playerA", "playerB", "playerC"],
            player=lambda seat: f"player{'ABC'[seat]}",
            at=lambda _: "1",
            lines=lines,
            emit=lines.append,
            floated=floated,
            payments=SimpleNamespace(
                float_for_unless=lambda _, who, __, paid: floated.append(
                    (who, paid[0].taps)
                )
            ),
        ),
    )


def pays(seat: int, n: int) -> dict[str, object]:
    return {"action": "Answer", "player": seat, "pick": {"n": n}}


def test_each_payer_taps_their_own_share() -> None:
    paid = position("priority", ["Island", "Sol Ring", "Forest"], [1, 2, 1])
    assert share(paid, 0, 3).taps == ["Island", "Sol Ring"]
    assert share(paid, 3, 1).taps == ["Forest"]


def test_players_who_are_not_asked_pay_zero() -> None:
    asked = position("pay-up-to", [], [])
    paid = position("priority", ["Island", "Island", "Forest"], [1, 1, 1])
    actions: list[Json] = [
        {"action": "Resolve"},
        pays(0, 2),
        pays(2, 1),
        {"action": "Assert"},
    ]
    run = exporter(actions, [position("priority", [], []), asked, asked, paid])
    resolving(run, run.trace[0])
    assert run.lines == ['setOptionalChoice(playerB, 1, "X=0");']
    run.index = 1
    assert answer(run, "playerA", asked, 2)
    run.index = 2
    assert answer(run, "playerC", asked, 1)
    assert run.lines[1:] == ['setChoice(playerA, "X=2");', 'setChoice(playerC, "X=1");']
    floated = cast(Any, run).floated
    assert floated == [("playerA", ["Island", "Island"]), ("playerC", ["Forest"])]
