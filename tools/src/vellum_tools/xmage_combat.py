"""Combat attacker, blocker, band and damage choices for the XMage exporter (`xmage.py`)."""

from __future__ import annotations

import re
from typing import TYPE_CHECKING, cast

from . import xmage_classes, xmage_commander
from .card_facts import Json, Unsupported
from .xmage_combat_costs import (
    costs_to_attack,
    costs_to_block,
    return_to_attack,
    tap_for_combat,
)
from .xmage_commander import PLAYERS
from .xmage_java import Faces, java_string
from .xmage_trample import (
    attacker_now,
    blocking_name,
    division_amounts,
    queued_amount,
    reaches_damage,
)

if TYPE_CHECKING:
    from .xmage import Exporter
    from .xmage_trace import Position


class Combat:
    def __init__(self, faces: Faces) -> None:
        self.faces = faces
        self.attackers: dict[int, list[str]] = {}
        self.targets: dict[int, dict[str, str]] = {}
        self.members: dict[int, dict[str, list[str]]] = {}
        self.blocks: dict[int, dict[str, str]] = {}
        # By turn, the creature each source's "blocks if able" binds (`xmage_answer`).
        self.required: dict[int, dict[str, str]] = {}
        self.trampled: set[int] = set()

    def has_banding(self, card: str) -> bool:
        return bool(re.search(r"^Banding\b", self.faces.oracle.get(card, ""), re.M))

    def answer(
        self, export: Exporter, action: Json, p: Position, source: str = ""
    ) -> None:
        """Queues a combat answer. `source` is the object whose ability is resolving, if any."""
        pick = cast(Json, action["pick"])
        kind, what = action["kind"], pick["pick"]
        damage_split = p.damage_split
        if "chosen_for" in action:
            raise Unsupported(
                "a block of another player's creature: XMage's test player looks for the "
                "blocker among its own"
            )
        if kind in ("Attacker", "Blocker") and what == "Done":
            return
        who = export.player(action["player"])
        if kind == "Attacker" and what in ("Card", "Band"):
            self.attack(
                export,
                action,
                p,
                who,
                cast(str, pick["card"]),
                cast(str | None, pick.get("first")),
            )
        elif kind == "Blocker" and what == "Card":
            self.block(export, action, p, who, cast(str, pick["card"]))
        elif kind == "DamageDivision" and what == "Number" and p.damage_choice:
            self.damage(export, p, who, cast(int, pick["n"]))
        elif kind == "DamageDivision" and what in ("Card", "Done") and damage_split:
            if what == "Done":
                if self.required.get(p.turn):
                    raise Unsupported(
                        "a damage division with automatically declared blockers"
                    )
                amounts = division_amounts(
                    damage_split,
                    self.attackers.get(p.turn, []),
                    self.blocks.get(p.turn, {}),
                )
                export.emit(f"setChoiceAmount({who}, {', '.join(map(str, amounts))});")
        elif kind == "AttackTarget" and what in ("DefendingPlayer", "Card", "Player"):
            # XMage asks with TargetDefender each time a creature enters attacking. The
            # target of a declared attacker was already consumed by attack().
            defender = xmage_commander.attack_target(
                action,
                export.player,
                java_string,
                p.object_name,
                xmage_commander.seat_count(export.setup),
            )
            # A class that asks with its own `TargetPlayerOrPlaneswalker`, which is no target
            # (Zara, Renegade Recruiter), takes the answer from the choice queue.
            chosen = (
                source != ""
                and xmage_classes.uses(source, "new TargetPlayerOrPlaneswalker(filter)")
                and xmage_classes.uses(source, "target.withNotTarget(true)")
            )
            command = "setChoice" if chosen else "addTarget"
            if chosen and not defender.startswith('"'):
                defender += ".getName()"
            export.emit(f"{command}({who}, {defender});")
        else:
            raise Unsupported(f"answering {kind} with {what}")

    @staticmethod
    def after_declaration(export: Exporter, action: Json, p: Position) -> Json | None:
        """The next choice after an attacker or blocker, including choices made silently."""
        index = export.index
        for offset, forced in enumerate(p.forced):
            if forced is action:
                # A forced declaration precedes the remaining choices at this position.
                if offset + 1 < len(p.forced):
                    return p.forced[offset + 1]
                break
        else:
            index += 1

        for i, (following, position) in enumerate(
            zip(export.actions[index:], export.trace[index:]), start=index
        ):
            if i > export.index and position.forced:
                return position.forced[0]
            if (position.turn, position.step) != (p.turn, p.step):
                break
            if following.get("action") != "Assert":
                return following
        return None

    def attack(
        self,
        export: Exporter,
        action: Json,
        p: Position,
        who: str,
        card: str,
        first: str | None,
    ) -> None:
        """XMage schedules individual attacks, then asks banders about joining same-target attackers."""
        targets = self.targets.setdefault(p.turn, {})
        self.attackers.setdefault(p.turn, []).append(card)
        if first is not None:
            defender = targets[first]
        else:
            defender = None
            following = self.after_declaration(export, action, p)
            if following is not None and following.get("kind") == "AttackTarget":
                export.taken.add(id(following))
                defender = xmage_commander.attack_target(
                    following,
                    export.player,
                    java_string,
                    p.object_name,
                    xmage_commander.seat_count(export.setup),
                )
            if defender is None:
                defender = export.opponent(cast(int, action["player"]))
        targets[card] = defender
        export.emit(
            f"attack({export.turn(p.turn)}, {who}, {java_string(p.object_name(card))}, {defender});"
        )
        seats = [s for s in range(len(PLAYERS)) if export.player(s) == defender]
        # A planeswalker is named instead, and is the other player's in a game of two.
        seat = seats[0] if seats else int(action["player"] == 0)
        costs = costs_to_attack(export, self.faces.oracle, seat, not seats, card)
        if costs and export.payments.asks_mana_type(who):
            raise Unsupported(
                "an attack cost paid from sources XMage chooses, one of which asks "
                "for a mana type"
            )
        for _ in range(costs):
            export.emit(f"setChoice({who}, true);")
        return_to_attack(export, self.faces.oracle, p, who, card, taxed=costs > 0)
        tap_for_combat(
            export, self.faces.oracle, p, who, card, "DeclareAttackers", taxed=costs > 0
        )

        if any(
            later.turn == p.turn
            and later.step == p.step
            and a.get("kind") == "Attacker"
            for a, later in zip(
                export.actions[export.index + 1 :], export.trace[export.index + 1 :]
            )
        ):
            return
        bands: dict[str, list[str]] = {}
        for a, later in zip(export.actions[: export.index + 1], export.trace):
            if (
                later.turn == p.turn
                and later.step == p.step
                and a.get("kind") == "Attacker"
            ):
                choice = cast(Json, a["pick"])
                if choice["pick"] == "Band":
                    chosen = cast(str, choice["card"])
                    leader = cast(str | None, choice.get("first"))
                    if leader is None:
                        bands[chosen] = [chosen]
                    else:
                        bands[leader].append(chosen)
        if bands and len(self.attackers[p.turn]) != len(targets):
            raise Unsupported("two attackers with the same name forming a band")
        self.members[p.turn] = bands
        grouped: set[str] = set()
        for attacker, target in targets.items():
            if attacker in grouped or not self.has_banding(attacker):
                continue
            partners = bands.get(attacker, [attacker])[1:]
            others = {
                name
                for name, to in targets.items()
                if name != attacker and to == target
            }
            for member in partners:
                export.emit(f"setChoice({who}, true);")
                export.emit(f"setChoice({who}, {java_string(member)});")
                others.remove(member)
            if not any(not self.has_banding(member) for member in partners):
                eligible = others - grouped
            else:
                eligible = {
                    member for member in others - grouped if self.has_banding(member)
                }
            if eligible:
                export.emit(f"setChoice({who}, false);")
            grouped.update(partners)

    def block(
        self, export: Exporter, action: Json, p: Position, who: str, card: str
    ) -> None:
        attackers = self.attackers.get(p.turn, [])
        if len(attackers) == 1:
            attacker = attacker_now(export.cards, attackers[0], p.combatants)
            # A creature put onto the battlefield attacking was never declared, and may be the
            # only one this creature can block.
            following = self.after_declaration(export, action, p)
            if following is not None and following.get("kind") == "BlockTarget":
                named = cast(str, cast(Json, following["pick"]).get("card"))
                if named and named not in (attackers[0], attacker):
                    export.taken.add(id(following))
                    attacker = named
        elif len(attackers) > 1:
            following = self.after_declaration(export, action, p)
            if following is None or following.get("kind") != "BlockTarget":
                raise Unsupported("a block target absent from the scenario trace")
            export.taken.add(id(following))
            selected = cast(Json, following["pick"])
            attacker = cast(str, selected.get("card"))
            if not attacker:
                raise Unsupported("a block target absent from the scenario trace")
        else:
            raise Unsupported(f"a block among {len(attackers)} declared attackers")
        blocks = self.blocks.setdefault(p.turn, {})
        blocks[card] = attacker
        # XMage declares a required block itself and still asks how the trampler assigns damage.
        if card not in self.required.get(p.turn, {}).values():
            # A face-down creature, such as a manifested card, has no name in XMage.
            blocker, blocked = p.object_name(card), p.object_name(attacker)
            blocker = blocking_name(export.setup, cast(int, action["player"]), blocker)
            export.emit(
                f"block({export.turn(p.turn)}, {who}, {java_string(blocker)}, {java_string(blocked)});"
            )
        seat = cast(int, action["player"])
        costs = costs_to_block(export, self.faces.oracle, attackers, card, seat)
        for _ in range(costs):
            export.emit(f"setChoice({who}, true);")
        tap_for_combat(
            export, self.faces.oracle, p, who, card, "DeclareBlockers", taxed=costs > 0
        )
        later = export.trace[export.index + 1 :]
        amount = queued_amount(self.faces, attacker, card, p, later)
        if amount is not None:
            if p.turn in self.trampled:
                raise Unsupported("a trampler blocked by more than one creature")
            self.trampled.add(p.turn)
            if not reaches_damage(p, later):
                return
            seat = cast(int, action["player"])
            export.emit(f"setChoiceAmount({export.opponent(seat)}, {amount});")

    def damage(self, export: Exporter, p: Position, who: str, amount: int) -> None:
        """XMage takes one list per source. Infer the last creature's share for two-way divisions."""
        choice = p.damage_choice
        assert choice is not None
        source = cast(str, choice["source"])
        first = cast(str, choice["recipient"])
        blocks = self.blocks.get(p.turn, {})
        if (
            source in self.targets.get(p.turn, {})
            and sum(
                bool(re.search(r"\btrample\b", self.faces.oracle.get(card, ""), re.I))
                for card in self.targets[p.turn]
            )
            > 1
        ):
            raise Unsupported(
                "trample assignments that depend on another trampler's choice"
            )
        if choice["recipients"] == 1:
            amounts = [amount]
        elif choice["recipients"] == 2:
            if source in blocks:
                target = blocks[source]
                group = next(
                    (
                        members
                        for members in self.members.get(p.turn, {}).values()
                        if target in members
                    ),
                    [target],
                )
                order = [name for name in self.targets[p.turn] if name in group]
            else:
                order = [name for name, target in blocks.items() if target == source]
            if len(order) != 2 or first not in order:
                raise Unsupported(
                    "an exact damage share with ambiguous combat recipients"
                )
            other = cast(int, choice["remaining"]) - amount
            amounts = [amount if name == first else other for name in order]
        else:
            raise Unsupported("exact combat damage among more than two creatures")
        joined = ", ".join(map(str, amounts))
        export.emit(f"setChoiceAmount({who}, {joined});")
