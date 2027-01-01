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
  would run at the priority they had before the object resolved; after an ability it first waits
  for the stack to hold that ability, since the counts that are left can already hold before the
  ability is activated. A command after the other player put something on an empty stack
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
    xmage_actions,
    xmage_answer,
    xmage_take,
    xmage_tap_each,
    xmage_unasked,
    xmage_arrange,
    xmage_assert,
    xmage_commander,
    xmage_costs,
    xmage_devour,
    xmage_division,
    xmage_entry_order,
    xmage_exile,
    xmage_forced,
    xmage_guards,
    xmage_join_mana,
    xmage_java,
    xmage_stack,
)
from .card_facts import (
    Cards,
    Json,
    Unsupported,
    payment_position,
)
from .trace_answers import xmage_as_their_own
from . import moved_counters, xmage_counters, xmage_start, xmage_time_travel
from .xmage_start import life_setup
from .xmage_take import flush_look_take, settle_unfinished, skip_absent_pick
from .xmage_payment import Payments
from .xmage_meld import meld_partner
from . import xmage_token_copies, xmage_trace
from .random_choices import activation_target
from .xmage_trace import (
    Combat,
    Position,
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
        self.restore_first_draw: bool = self.first_turn > 1 and setup["step"] in (
            "Untap",
            "Upkeep",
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
        self.cost_choices: set[int] = set()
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
        self.card_targets: list[tuple[str | None, str]] = []  # With its spell.
        # Conspire's taps, and those of a replicate cost, use XMage's choice queue after the answer
        # that pays the cost.
        self.conspire_taps_pending = 0
        self.division: tuple[list[Json], int] | None = None
        # After retargeting a copy, queue asserts and Resolves for the player who retargeted it.
        # The other player may have held priority before the copy was made.
        self.retargeted: str | None = None
        # Who passed for the last object to resolve, and its spell name if it was a spell.
        self.resolver: str | None = None
        self.resolved_spell: str | None = None
        # Where the last `Resolve` was made, and the player and stack of the last explicit pass.
        self.resolved_at: Position | None = None
        self.passed: tuple[str, list[Json]] | None = None
        # The (player, stack) last waited on before an assertion in the current Assert run.
        self.assert_stack: tuple[str, list[Json]] | None = None
        # Text of the last activated ability, for resolution-time skip checks.
        self.activated_text: str = ""
        self.random_targets: dict[int, Json] = {}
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
        self.hand_cards = xmage_unasked.HandCards()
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
            self.passed = None
        # Only the active player holds priority at an empty stack before the other player
        # acts, so only their extra pass is taken ahead of the stack it is meant for.
        active = who == "playerA" and self.turn(p.turn) % len(self.names) == 1
        unseen = self.passes.unseen_stacks(who, bool(p.stack)) if active else 0
        missed_passes = self.passes.before(
            who, self.waiting, bool(p.stack), starts=starts
        )
        for _ in range(unseen):
            self.emit(f"passPriority({self.at(p)}, {who});")
            self.emit(f"waitStackResolved({self.at(p)}, {who});")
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
            and trace[0].step == self.setup["step"]
            and ORDER.index(trace[0].step) >= ORDER.index("PrecombatMain")
        ):
            # XMage starts at the beginning of the turn and processes setup triggers
            # before the first main phase, where Vellum's script expects them to resolve.
            raise Unsupported("a setup trigger pending at the first main phase")
        xmage_guards.refuse_targeted_start_trigger(self)
        self.trace = trace
        self.actions = actions = [
            xmage_as_their_own(a, raw[i]) if i < len(raw) else a
            for i, a in enumerate(self.actions)
        ]
        self.random_targets = {
            i: target
            for i in range(len(actions))
            if (target := activation_target(actions, raw, i)) is not None
        }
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
            for roll in p.rolls if i - 1 not in self.random_targets else []:
                result = roll["result"]
                self.emit(f"setDieRollResult({self.player(roll['player'])}, {result});")
            xmage_unasked.forced_answers(self, p)
            if p.kind != "Mode":
                self.queue_modes()
            for flip in p.flips:
                won = "true" if flip["won"] else "false"
                self.emit(f"setFlipCoinResult({self.player(flip['player'])}, {won});")
            # A skipped assertion inside an unanswered decision adds no step to play.
            if action["action"] != "Assert" or p.kind in ("Priority", None):
                self.reach(p.turn, p.step)
            if action["action"] != "Answer":
                xmage_devour.end_scry(self)
            if action["action"] != "Answer" or action.get("kind") != "ChooseUpTo":
                flush_look_take(self)
            if action["action"] not in ("Answer", "Assert"):
                # A later resolution asks for its cards anew, even after a Done.
                self.hidden_picks = 0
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
        """The no XMage asks for each payment Vellum did not ask (`xmage_unasked.unasked`)."""
        xmage_unasked.unasked(self, p)

    def forced(self, answer: Json, p: Position) -> None:
        """A question with one answer that Vellum answered silently."""
        if not self.answered_past_stop(answer):
            xmage_forced.forced(self, answer, p)

    def answered_past_stop(self, answer: Json) -> bool:
        """Whether Vellum gave `answer` in a step that XMage never plays. Vellum plays on to its
        next decision, where the last assertions of a script can stand, and XMage stops before.
        """
        rest = list(zip(self.actions[self.index :], self.trace[self.index :]))
        if not rest or any(
            a["action"] != "Assert" or p.kind in ("Priority", None) for a, p in rest
        ):
            return False
        at = (
            self.turn(cast(int, answer["turn"])),
            ORDER.index(cast(str, answer["step"])),
        )
        return at > self.last and self.stops_at_last_step()

    def stops_at_last_step(self) -> bool:
        """Whether XMage stops in the last scripted step rather than in the one after it."""
        step = self.last[1]
        later = [s for s in EVERY_TURN if ORDER.index(s) > step]
        # A game still declaring blocks has dealt no combat damage. A stop after combat
        # would deal it, changing life totals and asking what its triggers ask.
        return ORDER[step] in ("DeclareBlockers", "EndOfCombat") or bool(
            ORDER[step] != "Untap"
            and later
            and (
                xmage_guards.targeted_trigger_at(
                    self, later[0], include_snapshot=True, include_copy_triggers=True
                )
                or xmage_guards.triggers_to_order(self, later[0])
            )
        )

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
        xmage_start.refuse_supplements(self.setup)
        xmage_start.refuse_marked_colors(self.setup)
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
                # XMage's setLife applies a life change while placing the starting cards.
                self.emit(f"{who}.initLife({life});")
            for entry in cast(list[Json], setup.get("counters", [])):
                kind = COUNTERS.get(cast(str, entry["kind"]))
                if kind is None:
                    raise Unsupported(f"starting {entry['kind']} counters on a player")
                self.emit(
                    f"setStartingCounters({who}, CounterType.{kind}, {entry['count']});"
                )
            for key in ("hand", "battlefield", "graveyard", "exile", "library"):
                if key == "battlefield":
                    battlefield = cast(list[Json], setup[key])
                    for index, permanent in xmage_entry_order.setup_order(battlefield):
                        xmage_entry_order.order_setup_untapped(
                            self, seat, battlefield[: index + 1]
                        )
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
            self.resolved_at = p
            meld_partner(self, p)
            xmage_division.resolving(self, who, p)
            moved_counters.resolving(self, p)
            xmage_join_mana.resolving(self, p)
            xmage_tap_each.resolving(self, p)
            self.lines.extend(resolution_skips(self, p))
            skip_absent_pick(self, p)
        elif kind == "PlayLand":
            who = self.player(action["player"])
            card = cast(str, action["card"])
            self.prepare(who, p)
            name = self.faces.land_back.get(card, card)
            xmage_guards.refuse_tapped_land_under_type_change(self, name)
            xmage_entry_order.order_entering_untapped(self, action["player"], name)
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
        elif kind == "EndEffect":
            self.special_action(action, p, f": End {action['card']} ")
        elif kind == "CancelDelayed" and self.cards.grants_paid_action(
            cast(str, action["card"])
        ):
            self.special_action(action, p, "Prevent the next ")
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

    def special_action(self, action: Json, p: Position, rule: str) -> None:
        """Takes the special action of the game's state that an effect of a card created, whose
        text contains `rule`: one that ends the effect, or one that can be paid for again and
        again. XMage's test player looks for its commands among the abilities of objects and so
        can't take it, so the player takes it in code, where XMage checks and pays its cost.
        """
        who = self.player(action["player"])
        self.prepare(who, p)
        self.pay(who, p, None)
        if p.stack:
            self.emit(p.stack_wait(self.at(p), who))
        source, text = java_string(cast(str, action["card"])), java_string(rule)
        self.emit(
            f'runCode("take a special action", {self.at(p)}, {who}, (info, player, game) -> {{ '
            "mage.abilities.SpecialAction taken = game.getState().getSpecialActions()"
            ".getControlledBy(player.getId(), false).values().stream()"
            f".filter(a -> a.getRule().contains({text}))"
            ".filter(a -> game.getObject(a.getSourceId()) == null"
            f" || game.getObject(a.getSourceId()).getName().equals({source}))"
            ".findFirst().orElseThrow(); "
            'org.junit.Assert.assertTrue("XMage does not take the special action", '
            "player.activateAbility(taken, game)); });"
        )

    def cast(self, action: Json, p: Position) -> None:
        xmage_actions.cast_spell(self, action, p)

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
        xmage_actions.activate(self, action, p)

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
        if id(action) not in self.taken and xmage_division.announce_trigger(
            self, action, p, of
        ):
            return
        if xmage_time_travel.queue(self, action, p):
            return
        if id(action) not in self.taken and not enter_as_copy:
            xmage_token_copies.order_first(
                self, action, cast("str | None", action.get("purpose", p.purpose))
            )
        xmage_answer.queue_answer(self, action, p, of, enter_as_copy=enter_as_copy)
        source = of or (cast(str, p.stack[-1]["name"]) if p.stack else None)
        xmage_take.end_different_powers(self, action, p, source)

    def stop(self) -> None:
        """Stops when XMage has completed the last scripted position."""
        xmage_guards.refuse_unresolved_may_trigger(self)
        xmage_guards.refuse_unresolved_targeted_enters_trigger(self)
        xmage_guards.refuse_pending_after_last_action(self)
        xmage_assert.leave_stack_unscripted(self)
        turn, step = self.last
        later = [s for s in EVERY_TURN if ORDER.index(s) > step]
        if self.stops_at_last_step():
            # XMage pauses after playing the stop step. Advancing past main or into
            # combat triggers can add choices that the final position never reached.
            self.emit(f"setStopAt({turn}, PhaseStep.{STEPS[ORDER[step]]});")
        elif later:
            xmage_guards.refuse_targeted_step_trigger(self, later[0])
            xmage_guards.refuse_cleanup_discard(self, later[0])
            self.emit(f"setStopAt({turn}, PhaseStep.{STEPS[later[0]]});")
        else:
            self.emit(f"setStopAt({turn + 1}, PhaseStep.UNTAP);")
        self.emit("execute();")
        self.lines.extend(self.ending)
