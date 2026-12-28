"""The XMage exporter: Vellum's scenarios as XMage JUnit tests (docs/engine-architecture.md,
section 17.2).

`vellum_scenario dump` writes every scenario with a trace: the turn, step, open decision, stack
and coin flips and die rolls each action began from, as Vellum played it. Vellum scripts decision
by decision; XMage's `CardTestPlayerBase` scripts commands by turn and step, run on a player's
priority in queue order, with the answers to questions in per-player queues (`addTarget`,
`setChoice`). The trace is what places each Vellum action as XMage commands:

- The setup's active player is playerA, and the setup's turn is XMage's turn 1, so the seats'
  draws line up. Libraries are exactly the setup's (`removeAllCardsFromLibrary`).
- A command at a position with an empty stack first waits for the stack to resolve
  (`waitStackResolved`); one at a position with a spell on the stack waits for that spell
  (`spellOnStack`), and one answering an ability with no spell on the stack waits for no
  spell to be there (`!spellOnStack`), or it would answer the spell that made the ability, such
  as Portable Hole's trigger. A spell that targets an ability also waits until the stack holds
  as many spells and abilities as Vellum's did (`waitStack`), or it could target another ability
  above it. `Resolve`, and passing priority over a non-empty stack, let one object resolve
  (`resolveTop`). An assertion of the other player then waits for the stack that is left, or it
  would run at the priority they had before the object resolved. A command after the other player put something on an empty stack
  first passes priority (`passPriority`), or it would run before that.
- Answers, including forced ones, are queued in order. The trace identifies entry copy
  choices directly. Card facts translate other questions that XMage asks differently.
- Coin flips and die rolls replay Vellum's results, and payments replay the sources Vellum
  tapped.
- Assertions run inside `runCode` at their position, through XMage's `assert*` family where it
  states the same fact and `VellumScenarioTest`'s helpers otherwise. The exporter skips Vellum's
  decision assertions, assertions between priority points and Tapped assertions after a payment
  whose sources XMage chose.
"""

from __future__ import annotations

import re
from collections import Counter
from typing import cast

from . import (
    xmage_answer,
    xmage_arrange,
    xmage_assert,
    xmage_commander,
    xmage_costs,
    xmage_devour,
    xmage_division,
    xmage_exile,
    xmage_forced,
    xmage_gift,
    xmage_guards,
    xmage_java,
    xmage_mana_choice,
    xmage_pool,
    xmage_retarget,
    xmage_recorded_mana,
    xmage_stack,
    xmage_waterbend,
)
from .card_facts import (
    Cards,
    Json,
    Unsupported,
    as_their_own,
    payment_position,
)
from . import moved_counters, xmage_counters, xmage_start
from .xmage_start import life_setup
from .xmage_take import (
    activated_take,
    flush_look_take,
    settle_unfinished,
    skip_absent_pick,
    take_leading_permanent,
    take_targets,
)
from .xmage_exile import asked_costs
from .xmage_payment import (
    REPEATED,
    Payments,
    cast_choices,
)
from .xmage_meld import meld_partner
from . import xmage_trace
from .xmage_trace import (
    Combat,
    ObjectPayment,
    Position,
    resolved_above,
    resolution_skips,
)
from .xmage_java import (
    battlefield_card,
    COUNTERS,
    EVERY_TURN,
    ORDER,
    STEPS,
    Export,
    Faces,
    activate_on_stack,
    java_string,
    mode_choice,
    spell_cast,
    sideboard_setup_cards,
    turn_face_up_rule,
)


class Exporter:
    """Translates one scenario into the statements of a test method."""

    def __init__(self, entry: Json, faces: Faces, export: Export) -> None:
        self.entry = entry
        self.faces = faces
        self.export = export
        self.cards = Cards(cast(Json, entry.get("cards", {})), faces.oracle)
        self.cards.snow = faces.snow
        actions = cast(list[Json], entry["actions"])
        self.cards.track_merges(actions)
        setup = cast(Json, entry["setup"])
        xmage_guards.drop_inert_grants(self.cards, setup, actions)
        self.setup: Json = setup
        self.first_turn: int = cast(int, setup["turn"])
        self.restore_first_draw: bool = (
            self.first_turn > 1 and setup["step"] == "Upkeep"
        )
        self.active: int = cast(int, setup["active"])
        self.names: list[str] = xmage_commander.names(setup)
        self.lines: list[str] = export.body
        self.combat = Combat(faces)
        self.last: tuple[int, int] = (1, ORDER.index(cast(str, setup["step"])))
        # Who must pass before their next command at an empty stack (`prepare`).
        self.step: tuple[int, str] = (0, "")
        self.waiting: set[str] = set()
        self.passes = xmage_guards.MissedPasses()
        # The scenario as `run` walks it: the actions, their positions, the index of the one at
        # hand, and the answers an earlier command already took (by `id`).
        self.actions: list[Json] = actions
        self.trace: list[Position] = []
        self.source_aliases: dict[tuple[str, int], str] = {}
        self.index = 0
        self.taken: set[int] = set()
        # Cards whose Plot special action was taken: XMage casts them as "Cast <card> using Plot".
        self.plotted: set[str] = set()
        # How often each player has cast each card (`xmage_exile.using_plot`).
        self.casts: Counter[tuple[int, str]] = Counter()
        self.modes: list[tuple[str, int]] = []
        self.mode_max: int = 0
        # How deep the stack was as those modes were asked for (`xmage_modes.answered`).
        self.mode_depth: int = 0
        # XMage takes all five color amounts in one choice.
        self.mana_distribution: list[int] = []
        # Each player's payments, which XMage may pay with sources of its own choosing.
        player_cards: dict[str, set[str]] = {}
        for seat, p in enumerate(cast(list[Json], setup.get("players", []))):
            who = self.player(seat)
            player_cards[who] = {
                cast(str, perm["card"])
                for perm in cast(list[Json], p.get("battlefield", []))
            }
        self.payments = Payments(self.cards, player_cards)
        # Targets of an "up to N" spec still to come when fewer than N were announced.
        self.targets_short: int | None = None
        self.targets_announced = 0  # The number announced for that spec.
        # The printed index of the last modal spell's one mode, or None if it had several.
        self.mode_picked: int | None = None
        self.announced_x: int | None = None  # The last X, which a target may count.
        # Conspire's taps use XMage's choice queue after the optional cost answer.
        self.conspire_taps_pending = 0
        self.division: tuple[list[Json], int] | None = None
        # After retargeting a copy, queue asserts and Resolves for the player who retargeted it.
        # The other player may have held priority before the copy was made.
        self.retargeted: str | None = None
        # Who passed for the last object to resolve, and its spell name if it was a spell.
        self.resolver: str | None = None
        self.resolved_spell: str | None = None
        # The (player, stack) last waited on before an assertion in the current Assert run.
        self.assert_stack: tuple[str, list[Json]] | None = None
        # Text of the last activated ability, for resolution-time skip checks.
        self.activated_text: str = ""
        # The resolving object and kind of the last answer, for XMage's untap shortcut.
        self.last_answer: tuple[str | None, str] = (None, "")
        self.hidden_picks = 0
        # After a yes to a `Cards.may_choose` ability's question: the command for the card chosen.
        self.may_choose: str | None = None
        # The zones of a "library and/or graveyard" search whose pick is still to come.
        self.searching_zones: int | None = None
        # Whether the opponent who takes turns with a revealed pile has been named.
        self.pile_opponent_named = False
        # The cards Vellum has picked so far to collect evidence as an ability resolves.
        self.evidence_picks = 0
        # The materials picked so far for a craft ability's cost.
        self.materials: list[str] = []
        # The counters an activation takes from among permanents, and the picks so far.
        self.counters_among: tuple[int, list[str]] | None = None
        # Whether one permanent gives all of those counters.
        self.counters_from_one = False
        self.clashing = False  # the last answer was a clash's top-or-bottom choice
        # A scry in progress: who scries, the cards for the bottom, and those ordered on top.
        self.scry: tuple[str, list[str], list[str]] | None = None
        # Whether those cards are a fateseal's, which XMage asks as a choice and not a target.
        self.fateseals = False
        # A dig-choose look in progress: who looks, the cards chosen so far, and the queue they go to.
        self.look_take: tuple[str, list[str], str] | None = None
        self.devour: tuple[str, list[str]] | None = None
        self.surveil: xmage_arrange.Surveil | None = None
        # A `Cards.takes` card cast but not yet resolved by its picks, and the cards chosen for the
        # hand by the one resolving.
        self.take_pending: str | None = None
        self.taking: list[str] | None = None
        # Cards whose activated ability takes cards only on some results of a die roll.
        self.rolled_takes: set[str] = set()
        # Picks still to come from the copy of a `Cards.takes` spell cast with casualty, which
        # XMage asks like the original's once its reflexive trigger has put the copy on the stack.
        self.copy_takes: dict[str, int] = {}
        # The `Cards.unless_pays` counterspells on the stack whose payer Vellum has not asked yet.
        self.unless_pays: dict[str, str] = {}
        self.hand_cards = xmage_answer.HandCards()
        # The payer of each ward trigger on the stack Vellum has not asked yet, bottom first.
        self.ward_payers: list[str] = []
        # The last target each spell or ability on the stack was given, by its name.
        self.targeted: dict[str, Json] = {}
        # Each spell on the stack that must change a target, with its controller, whose new
        # target Vellum has not asked for yet.
        self.changers: list[tuple[str, str]] = []
        # What the test checks after the game has run, for an outcome assertion.
        self.ending: list[str] = []
        # The last command of cards a player discards: who, their names, the line.
        self.discard_queued: tuple[str, list[str], str] | None = None
        self.keep_queued: tuple[str, list[str], str] | None = None

    def player(self, seat: object) -> str:
        if not isinstance(seat, int):
            return xmage_commander.PLAYERS[1]
        return xmage_commander.player_name(
            seat, self.active, xmage_commander.seat_count(self.setup)
        )

    def opponent(self, seat: int) -> str:
        return xmage_commander.opponent(self.setup, self.player, seat)

    def turn(self, turn: int) -> int:
        return turn - self.first_turn + 1

    def at(self, p: Position) -> str:
        """`turn, PhaseStep.STEP` for a position."""
        turn = self.turn(p.turn)
        if turn == 1 and STEPS[p.step] == "DRAW" and not self.restore_first_draw:
            raise Unsupported("the draw step of XMage's first turn, which it skips")
        return f"{turn}, PhaseStep.{STEPS[p.step]}"

    def emit(self, line: str) -> None:
        self.lines.append(line)

    def reach(self, turn: int, step: str) -> None:
        self.last = max(self.last, (self.turn(turn), ORDER.index(step)))

    def prepare(self, who: str, p: Position, starts: bool = False) -> list[int]:
        """Before a priority command of `who` at `p`. At an empty stack the command first waits
        for the stack to empty, and first passes priority if the other player has since put
        something on an empty stack: XMage runs a command whenever its player holds priority,
        which `who` also did before that. `starts` says this command puts something on the
        stack. Returns the trace indices of the resolutions covered by the queued passes.
        """
        step = (p.turn, p.step)
        if step != self.step:
            self.step = step
            self.waiting.clear()
            self.passes.forget()
            self.resolver = None
            self.resolved_spell = None
            self.assert_stack = None
        missed_passes = self.passes.before(who, self.waiting, bool(p.stack))
        for _ in missed_passes:
            self.emit(f"passPriority({self.at(p)}, {who});")
        if not p.stack:
            if who in self.waiting:
                self.emit(f"passPriority({self.at(p)}, {who});")
            self.emit(f"waitStackResolved({self.at(p)}, {who});")
        self.waiting.discard(who)
        if starts and not p.stack:
            self.waiting.update(n for n in self.names if n != who)
        return missed_passes

    def run(self) -> None:
        raw = cast(list[Json], self.entry["trace"])
        trace = [Position.of(t) for t in raw]
        for p in trace:
            for ref in p.sources():
                who, index = self.player(ref["player"]), cast(int, ref["index"])
                self.source_aliases[who, index] = f"vellum_source_{who}_{index}"
        self.arrange()
        for name in sorted({name for p in trace for _, name in p.renamed}):
            self.emit(f"nameSetByEffect({java_string(name)});")
        xmage_guards.refuse_repeated_phase(trace)
        if (
            trace
            and trace[0].stack
            and trace[0].step == self.setup["step"] == "PrecombatMain"
        ):
            # XMage starts at the beginning of the turn and processes setup triggers
            # before the first main phase, where Vellum's script expects them to resolve.
            raise Unsupported("a setup trigger pending at the first main phase")
        xmage_guards.refuse_targeted_start_trigger(self)
        self.trace = trace
        self.actions = actions = [
            as_their_own(a, raw[i].get("decides_for")) if i < len(raw) else a
            for i, a in enumerate(self.actions)
        ]
        for i, (action, p) in enumerate(zip(actions, trace)):
            self.index = i
            if p.kind == "X" and i > 0 and trace[i - 1].kind == "Mode":
                # Vellum announces a spell's modes before its X (CR 601.2b), and the
                # exporter's queue of targets and X choices is in XMage's order.
                raise Unsupported("an X announced after the modes of a modal spell")
            if p.kind == "Priority":
                self.payments.resolve_at = None
            self.unasked(p)
            xmage_forced.refuse_unaskable(self, p)
            # A roll precedes the picks among its results, which XMage takes from one queue.
            for roll in p.rolls:
                result = roll["result"]
                self.emit(f"setDieRollResult({self.player(roll['player'])}, {result});")
            xmage_answer.forced_answers(self, p)
            if p.kind != "Mode":
                self.queue_modes()
            for flip in p.flips:
                won = "true" if flip["won"] else "false"
                self.emit(f"setFlipCoinResult({self.player(flip['player'])}, {won});")
            self.reach(p.turn, p.step)
            if action["action"] != "Answer":
                xmage_devour.end_scry(self)
            if action["action"] != "Answer" or action.get("kind") != "ChooseUpTo":
                flush_look_take(self)
            p.check_simultaneous_emblem_triggers()
            self.act(action, p)
            if i + 1 < len(trace):
                if (
                    action["action"] == "Answer"
                    and p.kind != "Priority"
                    and self.resolver is None
                ):
                    xmage_stack.resolve_cast_after_choice(self, p, trace[i + 1])
                elif action["action"] == "Cast" and not (
                    i + 1 < len(self.actions)
                    and self.actions[i + 1]["action"] == "Resolve"
                ):
                    xmage_stack.resolve_cast_without_choice(
                        self, action, p, trace[i + 1]
                    )
            kept = action["action"] == "Answer" and p.kept is not None
            if not p.stack or not (kept or action["action"] in ("Assert", "Resolve")):
                self.retargeted = None
        self.queue_modes()
        if self.mana_distribution:
            raise Unsupported("a partial choice of mana colors")
        xmage_devour.end_scry(self)
        flush_look_take(self)
        if self.surveil is not None:
            raise Unsupported("an unfinished surveil choice")
        settle_unfinished(self, trace)
        xmage_guards.refuse_unanswered_scry(trace)
        self.stop()

    def queue_modes(self, *, skip: bool = False) -> None:
        # XMage visits the selected modes in selection order. Number them from one and
        # queue them in printed order so its targets and effects follow Vellum's order.
        if not self.modes:
            self.mode_max = 0
            return
        who = self.modes[0][0]
        self.mode_picked = self.modes[0][1] if len(self.modes) == 1 else None
        for who, mode in sorted(self.modes, key=lambda entry: entry[1]):
            self.emit(mode_choice(who, mode))
        if skip or self.mode_max > len(self.modes):
            self.emit(f"setModeChoice({who}, TestPlayer.MODE_SKIP);")
        self.modes.clear()
        self.mode_max = 0

    def unasked(self, p: Position) -> None:
        """The no XMage asks for each payment Vellum did not ask (`xmage_answer.unasked`)."""
        xmage_answer.unasked(self, p)

    def forced(self, answer: Json, p: Position) -> None:
        """A question with one answer that Vellum answered silently."""
        xmage_forced.forced(self, answer, p)

    def arrange(self) -> None:
        for name in self.names:
            self.emit(f"removeAllCardsFromLibrary({name});")
        self.emit("skipInitShuffling();")
        # XMage's shared random source is unseeded, so a shuffle drew other cards each run.
        self.emit(f"mage.util.RandomUtil.setSeed({cast(int, self.setup['seed'])}L);")
        start = cast(str, self.setup["step"])
        self.export.seats = xmage_commander.seats_annotation(self.setup)
        # XMage runs the opening main phase's action and triggers before giving priority.
        if ORDER.index(start) >= ORDER.index("PrecombatMain"):
            self.emit("skipOpeningMainStart();")
        # XMage would repeat the triggers of the steps of the start turn that Vellum passed.
        if ORDER.index(start) >= ORDER.index("Upkeep"):
            self.emit(f"skipStepTriggersBefore(PhaseStep.{STEPS[start]});")
        self.lines += xmage_commander.first_draw_lines(self.setup)
        # XMage's duel skips its first draw (CR 103.8a). A later Vellum upkeep still has a draw.
        if self.restore_first_draw:
            self.emit(
                'runCode("restore the draw step", 1, PhaseStep.UPKEEP, playerA, '
                "(info, player, game) -> game.getState().getTurnMods()"
                ".useNextSkipStep(player.getId(), PhaseStep.DRAW));"
            )
        if self.setup.get("ante"):
            raise Unsupported("a game for ante, which XMage doesn't play")
        xmage_start.refuse_day_made_by_setup(self.setup, self.faces.oracle)
        self.lines.extend(xmage_java.at_start(self.setup, self.first_turn, self.player))
        self.lines.extend(
            life_setup(self.setup, self.first_turn, self.player, self.cards)
        )
        self.lines.extend(
            xmage_start.turns_setup(
                self.setup, self.first_turn, self.player, self.cards
            )
        )
        self.lines.extend(
            xmage_start.decline_start_triggers(
                self.setup, self.first_turn, self.player, self.cards
            )
        )
        self.cards.refuse_identical_damage_replacements(self.setup)
        for seat, setup in enumerate(cast(list[Json], self.setup["players"])):
            who = self.player(seat)
            life = cast(int, setup["life"])
            if life != xmage_commander.start_life(self.setup):
                self.emit(f"setLife({who}, {life});")
            for entry in cast(list[Json], setup.get("counters", [])):
                kind = COUNTERS.get(cast(str, entry["kind"]))
                if kind is None:
                    raise Unsupported(f"starting {entry['kind']} counters on a player")
                self.emit(
                    f"setStartingCounters({who}, CounterType.{kind}, {entry['count']});"
                )
            for key in ("hand", "battlefield", "graveyard", "exile", "library"):
                if key == "battlefield":
                    for index, permanent in enumerate(cast(list[Json], setup[key])):
                        xmage_guards.refuse_setup_discard_replacement(
                            self, permanent, cast(list[str], setup["hand"])
                        )
                        self.permanent(who, permanent, start, index)
                    continue
                zone = "EXILED" if key == "exile" else key.upper()
                names = cast(list[str], setup[key])
                if key == "hand" and any(
                    re.search(
                        r"^Exile this card from your hand: Add ",
                        self.cards.oracle.get(self.cards.printed_name(n), ""),
                        re.M,
                    )
                    for n in names
                ):
                    # XMage's test player pays only from permanents: a card in a hand that
                    # makes mana is never offered to its payment, and a cast command with
                    # no source for the mana is refused.
                    raise Unsupported("a mana ability of a card in a hand")
                # XMage adds these cards to the top, so enter them bottom first.
                for name in (
                    reversed(names) if key in ("graveyard", "library") else names
                ):
                    printed = java_string(self.cards.printed_name(name))
                    self.emit(f"addCard(Zone.{zone}, {who}, {printed});")
            self.lines.extend(sideboard_setup_cards(who, setup, self.cards))
        self.lines.extend(
            xmage_commander.setup_lines(
                self.setup,
                self.player,
                lambda c: java_string(self.cards.printed_name(c)),
            )
        )
        self.emit("setStrictChooseMode(true);")

    def source_alias(self, ref: Json) -> str:
        return self.source_aliases[self.player(ref["player"]), cast(int, ref["index"])]

    def permanent(self, who: str, permanent: Json, start: str, index: int) -> None:
        xmage_guards.refuse_untapped_vault(self, who, permanent)
        xmage_guards.refuse_setup_choice(self, permanent)
        xmage_guards.refuse_unfiltered_copy_of_hand_cast(self, who, permanent)
        alias = self.source_aliases.get((who, index))
        self.lines.extend(
            battlefield_card(
                self.faces, self.cards, who, permanent, start, index, alias
            )
        )

    def act(self, action: Json, p: Position) -> None:
        kind = cast(str, action["action"])
        prev_resolver = self.resolver
        if kind != "Assert":
            self.assert_stack = None
        if kind not in ("Assert", "Answer", "Resolve"):
            self.resolver = None
            self.resolved_spell = None
        if kind == "Assert":
            xmage_assert.check(self, cast(Json, action["assertion"]), p)
        elif kind == "AdvanceTo":
            self.reach(cast(int, action["turn"]), cast(str, action["step"]))
        elif kind == "Resolve":
            if p.decider is None:
                raise Unsupported("resolves after the game is over")
            if p.kind != "Priority":
                return
            deciding = self.player(p.decider)
            who = self.retargeted or deciding
            self.prepare(who, p)
            if who != deciding or (p.stack and prev_resolver not in (None, who)):
                # This player's queue may run before the other player's resolve has finished
                # or made its copies. Wait until the stack holds the objects this action expects.
                self.emit(p.stack_wait(self.at(p), who))
            self.payments.resolve_at = (p.turn, p.step, len(self.lines))
            self.emit(f"resolveTop({self.at(p)}, {who});")
            self.passes.resolved(self.waiting, self.index)
            self.resolver = who
            self.resolved_spell = p.spell_on_top()
            meld_partner(self, p)
            xmage_division.resolving(self, who, p)
            moved_counters.resolving(self, p)
            self.lines.extend(
                resolution_skips(
                    self.cards,
                    p,
                    self.trace[self.index + 1 : self.index + 2],
                    self.actions[self.index + 1 : self.index + 2],
                    self.at(p),
                    self.player,
                    self.actions[: self.index],
                )
            )
            skip_absent_pick(self, p)
        elif kind == "PlayLand":
            who = self.player(action["player"])
            card = cast(str, action["card"])
            self.prepare(who, p)
            name = self.faces.land_back.get(card, card)
            xmage_guards.refuse_tapped_land_under_type_change(self, name)
            xmage_guards.order_entering_untapped(self, action["player"], name)
            selector = xmage_exile.land_selector(self, action, p, name)
            self.emit(f"playLand({self.at(p)}, {who}, {java_string(selector)});")
            following = self.actions[self.index + 1 : self.index + 2]
            if not following or following[0].get("kind") != "ChooseUpTo":
                oracle = self.cards.oracle.get(name, "")
                for line in xmage_start.reveal_skip(oracle, who):
                    self.emit(line)
        elif kind == "Cast":
            self.cast(action, p)
        elif kind == "Activate":
            self.activate(action, p)
        elif kind == "Answer":
            self.answer(action, p, enter_as_copy=p.enter_as_copy)
        elif kind == "TurnFaceUp":
            self.turn_face_up(action, p)
        elif kind == "Unlock":
            self.unlock(action, p)
        elif kind == "PlotTop":
            xmage_exile.plot_top(self, action, p)
        else:
            raise Unsupported(f"action {kind}")

    def turn_face_up(self, action: Json, p: Position) -> None:
        who = self.player(action["player"])
        card = cast(str, action["card"])
        self.prepare(who, p)
        self.pay(who, p, None)
        xmage_costs.phyrexian_life(self, who, "")
        text = turn_face_up_rule(
            self.cards, card, self.faces.mana_cost[card], card in p.morphed
        )
        self.emit(activate_on_stack(self.at(p), who, text, p.topmost_spell()))
        if "{X}" in text:
            xmage_costs.unasked_x(self, who)

    def unlock(self, action: Json, p: Position) -> None:
        """Unlocks a door of a Room, a special action XMage names by the side of the door."""
        who = self.player(action["player"])
        card, door = cast(str, action["card"]), cast(str, action["door"])
        self.prepare(who, p)
        self.pay(who, p, None)
        xmage_costs.phyrexian_life(self, who, "")
        halves = [cast(str, face["name"]) for face in self.cards.faces[card][:2]]
        side = "left" if door == halves[0] else "right"
        text = f"{self.faces.mana_cost[door]}: Unlock the {side} half"
        self.emit(activate_on_stack(self.at(p), who, text, p.topmost_spell()))

    def cast(self, action: Json, p: Position) -> None:
        self.conspire_taps_pending = 0
        who = self.player(action["player"])
        card = cast(str, action["card"])
        face = cast(int, action["face"])
        chosen = spell_cast(self.cards, card, face, p.supported_castings(action))
        xmage_retarget.cast_changer(self, card, who)
        xmage_guards.refuse_payment_taken_unasked(
            self.cards.card_of(card), self.faces.oracle.get(card, "")
        )
        name = chosen.command
        name += xmage_exile.using_plot(self, action)
        if xmage_exile.own_ability_cast(self, action, p, face):
            return
        no_mana = self.cards.forbids_spending_mana(card, face)
        objects = ObjectPayment.after_cast(self.actions, self.trace, self.index)
        # A split card is cast from its graveyard as one of its halves, never fused.
        split_half = self.cards.shapes.get(card) in ("Split", "Room") and face in (0, 1)
        whole = face == 0 and name == card
        if card in p.flashback and name == chosen.name and (whole or split_half):
            if objects is not None:
                raise Unsupported("flashback with convoke or improvise")
            xmage_exile.flashback(self, action, p, name)
            return
        missed_passes = self.prepare(who, p, starts=True)
        xmage_costs.phyrexian_life(self, who, self.faces.mana_cost.get(card, ""))
        xmage_stack.wait_for_top(self, who, p, missed_passes=missed_passes)
        # Even tapping a mana source gives the other test player another priority.
        # Wait for the earlier trigger before starting to pay for the response.
        spell = p.topmost_spell()
        if spell is not None and not self.cards.targets_abilities(card, chosen.face):
            self.lines.extend(
                resolved_above(
                    self.trace, self.index, self.at(p), who, self.cards.split_second
                )
            )
        cast_payment = None
        if objects is None:
            paid = self.payment()
            cast_payment = self.payments.for_triggering_cast(who, p, paid)
            if cast_payment is None and face == 0 and not action["costs"]:
                cast_payment = xmage_recorded_mana.for_cast(self, who, p, paid, card)
            if cast_payment is None:
                self.pay(who, p, None)
        else:
            if objects.delve and objects.objects and not no_mana:
                raise Unsupported("delve combined with convoke or improvise")
            cost = self.faces.mana_cost.get(card, "")
            if (
                face != 0
                or action["costs"]
                or any(s in cost for s in ("{S}", "{C}"))
                or "/" in cost
                and not no_mana
            ):
                raise Unsupported(f"{objects.purpose} with a nonstandard mana cost")
            self.taken.update(map(id, objects.answers))
        # After the payment's mana sources, whose colors XMage asks before the cost.
        xmage_answer.settled_first_cost(self, action, p)
        # XMage's stack clause asks for a spell anywhere on the stack, so a cast in response to
        # an ability above a spell (a storm trigger above its spell) waits for that spell too.
        targets = "TestPlayer.NO_TARGET"
        targets_in_cast = self.cards.targets_in_cast(card, chosen.face)
        if self.cards.targets_abilities(card, chosen.face):
            names = take_targets(self, action["player"])
            spells_by_name = {item["name"] for item in p.stack if item["spell"]}
            targets = java_string(
                "^".join(
                    n if targets_in_cast and n in spells_by_name else p.stack_ability(n)
                    for n in names
                )
            )
            # XMage names the ability by its prefix alone and takes any ability on the stack,
            # so the cast waits for the stack Vellum cast it at.
            self.emit(p.stack_wait(self.at(p), who))
        elif targets_in_cast:
            targets = java_string("^".join(take_targets(self, action["player"])))
        elif first := take_leading_permanent(self, action["player"]):
            targets = java_string(first)
        if p.stack and not any(cast(bool, item["spell"]) for item in p.stack):
            # XMage's spell abilities are named "Cast <card>"; an ability's text is its rule.
            self.emit(
                f"castSpell({self.at(p)}, {who}, {java_string(name)}, {targets}, "
                f'"Cast ", StackClause.WHILE_NOT_ON_STACK);'
            )
        elif spell is None and targets == "TestPlayer.NO_TARGET":
            self.emit(f"castSpell({self.at(p)}, {who}, {java_string(name)});")
        elif spell is None:
            self.emit(
                f"castSpell({self.at(p)}, {who}, {java_string(name)}, {targets});"
            )
        else:
            self.emit(
                f"castSpell({self.at(p)}, {who}, {java_string(name)}, {targets}, "
                f"{java_string(spell)});"
            )
        cost_face = face if chosen.face is None else chosen.face
        conspire = self.cards.casting_bit(card, "Conspire", cost_face)
        self.conspire_taps_pending = (
            2 if conspire is not None and chosen.costs >> conspire & 1 else 0
        )
        xmage_division.queue_cast(self, who, p, card, cost_face, chosen.costs)
        following = self.trace[self.index + 1 : self.index + 2]
        self.lines.extend(
            cast_choices(
                self.cards,
                who,
                card,
                asked_costs(self.cards, chosen.costs),
                cost_face,
                at=self.at(p),
                asks_replicate=bool(following and following[0].purpose in REPEATED),
            )
        )
        xmage_gift.promise(self, who, card, chosen.costs, cost_face)
        xmage_counters.starts_paying(
            self,
            xmage_counters.cast_option_parts(self, card, cost_face, chosen.costs),
        )
        teamwork = self.cards.casting_bit(card, "Teamwork", cost_face)
        if teamwork is not None and chosen.costs >> teamwork & 1:
            xmage_costs.crew_picks(self, who, p)
        if cast_payment is not None:
            self.emit(cast_payment)
        elif objects is None and face == 0 and not action["costs"]:
            xmage_pool.spend_recorded(self, who, self.faces.mana_cost.get(card, ""))
        if objects is not None:
            if no_mana:
                self.lines.extend(xmage_exile.object_only_payment(who, objects))
                self.payments.as_made = True
            else:
                self.emit(self.payments.for_cast(who, objects))
        if self.cards.unless_pays(card, chosen.face):
            self.unless_pays[chosen.name] = xmage_retarget.target_controller(
                self, action["player"], card
            )
        if self.cards.takes(card, chosen.face) is not None:
            self.take_pending = chosen.name
            casualty = self.cards.casting_bit(card, "Casualty", cost_face)
            if casualty is not None and chosen.costs >> casualty & 1:
                self.copy_takes[chosen.name] = 1

    def pay(
        self, who: str, p: Position, source: str | None, *, mana_only: bool = False
    ) -> None:
        """Replay the trace's payment for the action at hand (`Payments.pay`), excluding
        `source`, an activated ability's own tap."""
        position = self.payment()
        if position is not None and position.purpose == "waterbend":
            position = xmage_trace.waterbend_payment(
                self.actions, self.trace, self.index
            )
        if position is None:
            self.payments.as_made = False
            return
        if mana_only:
            position = xmage_costs.without_cost_taps(position)
        self.lines.extend(xmage_guards.checked_payment(self, who, p, position, source))

    def payment(self) -> Position | None:
        at = payment_position(self.actions, [vars(p) for p in self.trace], self.index)
        return self.trace[at] if at is not None else None

    def activate(self, action: Json, p: Position) -> None:
        who = self.player(action["player"])
        card = cast(str, action["card"])
        written, how, index = self.cards.ability_card(card, action["ability"])
        self.cards.refuse_limited_mana(written, how, index)
        priced = self.cards.priced_activation_text(written, how, index)
        mana = self.cards.instant_mana_text(written, how, index)
        if mana is None and how == "Own":
            mana = priced or self.cards.tap_mana_text(written, how, index)
        if mana:
            self.prepare(who, p, starts=True)  # off the stack (CR 605.3b)
            if priced:
                self.pay(who, p, card)
                if " or " in mana:
                    mana = xmage_mana_choice.split_mana_choice(self, mana)
            self.emit(self.cards.tap_source(self.at(p), who, card, mana))
            self.lines.extend(
                xmage_mana_choice.tapped_as_cost(self, who, card, (written, how, index))
            )
            if xmage_mana_choice.COMBINATION in mana:
                self.emit(xmage_mana_choice.combination_choice(self, who, mana))
            return None
        text = xmage_costs.ability_text(self.cards, written, how, index)
        if text is None:
            raise Unsupported(f"{card}'s ability {how} {index}")
        taps_itself = xmage_guards.taps_itself(self.cards, written, how, index)
        if taps_itself:
            xmage_guards.refuse_tapped_by_xmage(self, who, card)
        # Foretell, plot and suspend are special actions, which use no stack (CR 116.2).
        missed_passes = self.prepare(
            who, p, starts=not text.startswith(("Foretell", "Plot", "Suspend"))
        )
        # Only a {T} cost taps the source for itself; otherwise Vellum may have tapped it for mana.
        tapped = xmage_costs.taps_others(self.cards, written, how, index)
        xmage_stack.wait_for_top(self, who, p, missed_passes=missed_passes)
        self.pay(who, p, card if taps_itself else None, mana_only=tapped)
        xmage_costs.phyrexian_life(self, who, text.partition(":")[0])
        xmage_counters.remove_any_counters(self, who, written, how, index)
        xmage_counters.activated(self, written, how, index)
        activated_take(self, card, how, index)
        if text.startswith("Plot"):
            self.plotted.add(card)
        # VellumScenarioTest uses the name before the tab to disambiguate shared prefixes.
        # A face-down permanent has no name there (CR 708.2a).
        source = self.source_alias(p.source_ref) if p.source_ref else card
        named = text if card in p.face_down else f"{source}\t{text}"
        self.activated_text = text
        self.emit(activate_on_stack(self.at(p), who, named, p.spell_on_top()))
        xmage_pool.spend_for_ability(self, who, written, how, index)
        if text.startswith("Cycling"):
            xmage_costs.free_cycling(self, who, card, p)
        if "waterbend {" in text.partition(":")[0].lower():
            if not xmage_waterbend.picks_next(self):
                xmage_waterbend.stop(self, who, p)
        # XMage reads the X of a discard from the target, and asks only the X of a sacrifice.
        if not any(
            part["action"] == "Discard"
            for part in xmage_counters.cost_parts(self, written, how, index)
        ):
            xmage_costs.settled_x(self, who)
        if ability := self.cards.ability(written, how, index):
            instructions = cast("list[Json]", ability.get("instructions", []))
            xmage_division.queue(self, instructions, who, p)
            self.division = xmage_division.waiting(self, card, instructions)
        if text.startswith(("Crew", "Saddle")):
            parts = xmage_counters.cost_parts(self, written, how, index)
            xmage_costs.crew_picks(
                self,
                who,
                p,
                alternate=xmage_costs.alternate_crew_power(parts) is not None,
            )

    def answer(
        self,
        action: Json,
        p: Position,
        of: str | None = None,
        *,
        enter_as_copy: bool = False,
    ) -> None:
        """Queues one answer's commands. `of` names what it answers where the stack at `p` no
        longer holds it, as for a forced answer of a spell that has since resolved."""
        xmage_answer.queue_answer(self, action, p, of, enter_as_copy=enter_as_copy)

    def stop(self) -> None:
        """Stops when XMage has completed the last scripted position."""
        xmage_guards.refuse_unresolved_may_trigger(self)
        xmage_guards.refuse_unresolved_targeted_enters_trigger(self)
        xmage_assert.leave_stack_unscripted(self)
        turn, step = self.last
        later = [s for s in EVERY_TURN if ORDER.index(s) > step]
        if ORDER[step] == "EndOfCombat" or (
            ORDER[step] != "Untap"
            and later
            and xmage_guards.targeted_trigger_at(
                self, later[0], include_snapshot=True, include_copy_triggers=True
            )
        ):
            # XMage pauses after playing the stop step. A trigger in the next step
            # could ask for a target itself or copy a creature with an enters trigger.
            self.emit(f"setStopAt({turn}, PhaseStep.{STEPS[ORDER[step]]});")
        elif later:
            xmage_guards.refuse_targeted_step_trigger(self, later[0])
            xmage_guards.refuse_cleanup_discard(self, later[0])
            self.emit(f"setStopAt({turn}, PhaseStep.{STEPS[later[0]]});")
        else:
            self.emit(f"setStopAt({turn + 1}, PhaseStep.UNTAP);")
        self.emit("execute();")
        self.lines.extend(self.ending)
