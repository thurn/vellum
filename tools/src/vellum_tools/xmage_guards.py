"""Scenarios the XMage exporter (`xmage.py`) refuses where XMage's own choices would make the
test fail for a reason that is not a rules difference."""

from __future__ import annotations

from typing import TYPE_CHECKING, cast

from .card_facts import Cards, Json, Unsupported

if TYPE_CHECKING:
    from .xmage import Exporter


def taps_itself(cards: Cards, card: str, how: str, index: int) -> bool:
    """Whether paying the ability's cost taps its own source ({T}, CR 602.2b). An ability
    that doesn't, as Mutavault's "{1}: ..." doesn't, leaves its source free to be tapped
    for the mana that pays for it. An ability the exporter cannot read is assumed to."""
    ability = cards.ability(card, how, index)
    if ability is None:
        return True
    parts = cast(list[Json], cast(Json, ability.get("cost", {})).get("parts", []))
    return any(p["action"] == "Tap" and p.get("of") == "This" for p in parts)


def refuse_untapped_vault(exporter: Exporter, who: str, permanent: Json) -> None:
    """Refuses an untapped permanent of player A that enters tapped and doesn't untap (Time
    Vault). XMage's setup applies the replacement effect, so the permanent starts tapped, and
    the first untap step does not untap it, so an ability of the scenario that taps it is
    never activatable, and at the start of turn 1 XMage asks its controller whether to skip
    the turn ("Missing CHOICE def") where Vellum's setup has asked nothing. Player B's
    permanents are untapped by `untapAtStart`."""
    if who != "playerA" or permanent["tapped"]:
        return
    oracle = exporter.cards.oracle.get(cast(str, permanent["card"]), "")
    if "enters tapped" in oracle and "doesn't untap during your untap step" in oracle:
        raise Unsupported(
            f"an untapped {permanent['card']} in the starting position, which XMage "
            "puts onto the battlefield tapped and never untaps"
        )


def refuse_tapped_by_xmage(exporter: Exporter, who: str, card: str) -> None:
    """Refuses a {T} ability of `card` after XMage chose the sources of an earlier payment of
    `who`. A source that can make mana (a fetch land under Yavimaya, Cradle of Growth, which
    makes every land a Forest) may be one XMage tapped for it, so the ability is no longer
    activatable there ("Can't find ability to activate")."""
    if who in exporter.payments.left_to_xmage and (
        exporter.cards.change_land_types()
        or any(a["kind"] == "Mana" for a in exporter.cards.abilities(card))
    ):
        raise Unsupported(
            f"{card}'s {{T}} ability after XMage chose a payment's sources"
        )


def refuse_targeted_step_trigger(exporter: Exporter, step: str) -> None:
    """Refuses a stop at a step that a permanent of the setup has a targeted trigger for.
    XMage puts that trigger on the stack, and asks its controller for the target, as the
    step begins, before it stops there, where Vellum's last position is before the step.
    The script has no target for it ("Missing TARGET def")."""
    for seat in cast(list[Json], exporter.setup["players"]):
        for permanent in cast(list[Json], seat.get("battlefield", [])):
            for a in exporter.cards.abilities(
                cast(str, permanent["card"]), cast(int, permanent.get("face", 0))
            ):
                if (
                    a["kind"] == "Triggered"
                    and a.get("trigger") == "Step"
                    and a.get("trigger_step") == step
                    and a.get("targets")
                ):
                    raise Unsupported(
                        f"a stop at {step}, which {permanent['card']}'s targeted "
                        "trigger begins"
                    )
