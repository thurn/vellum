//! The turn and the game's own bookkeeping, with the mutators that write them (architecture
//! §4.4; the crate's contract, "Mutators"): where the game is in its turns, who holds
//! priority, the budgets of the profile, and how the game ended.
//!
//! The kernel moves the turn as it is told and holds none of its rules: which step follows
//! which, what a step's turn-based actions are and when a budget stalls the game are
//! `vellum_engine`'s. Each mutator keeps what must agree: passes with priority, the per-turn
//! counts with the turn.
//!
//! Implements: none. The turn record stores progress through the turn and priority.

pub(crate) mod begun;
pub(crate) mod plan;
mod shared;

use vellum_card::TurnStep;

use std::num::NonZeroU16;

use crate::bitboard::Bitboard;
use crate::decision::Outcome;
use crate::effects::{Continuous, Subject};
use crate::event::{Event, Sink};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Seating as _, Table};
use crate::reference::Permanents;
use crate::rule_changes::RuleId;
use crate::stack::DelayedTrigger;
use crate::state::{Budgets, Duration, State};
use crate::static_ability::Inputs;
use crate::table::{Capability, GameTable};

/// Where the game is in its turns (architecture §4.4).
///
/// Written only by [`State`]'s mutators: nothing outside the crate reaches one to write. The
/// fields are `pub(crate)`: other crates read them through the getters.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent per-turn facts, each read on its own"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turn {
    /// 0 before the first turn.
    pub(crate) number: u16,
    pub(crate) active: Seat,
    pub(crate) starting_player: Seat,
    pub(crate) step: TurnStep,
    /// The player with priority.
    pub(crate) priority: Seat,
    /// Players who have passed in succession (see CR 117.4).
    pub(crate) passes: u8,
    /// The cleanup step is checking for state-based actions (see CR 514.3a): if none are
    /// performed, the turn ends instead of a player receiving priority.
    pub(crate) cleanup_check: bool,
    /// Creatures were declared as attackers this combat, or its declare blockers step has begun
    /// with creatures put onto the battlefield attacking, so the declare blockers and combat
    /// damage steps happen even if none is attacking any more
    /// (see [CR 508.8](https://yawgatog.com/resources/magic-rules/#R5088)).
    pub(crate) attacked: bool,
    /// The player controlling the active player now, if another player does
    /// (see [CR 724.1]): "The affected player is controlled during the entire turn; the effect
    /// doesn't end until the beginning of the next turn." [`State::begin_turn`] sets it, and
    /// [`crate::effects::control`] for a combat phase alone.
    ///
    /// [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
    pub(crate) controller: Option<Seat>,
    /// Control of a player for part of a resolution: `(controlled, controller)` (see [CR 724.2]),
    /// while they search their library ([`vellum_card::ControlSpan::WhileSearching`]) or until a
    /// spell has finished resolving ([`vellum_card::ControlSpan::ThisResolution`]). Takes precedence
    /// over [`Self::controller`] for that player until it ends, and works even when they are not
    /// the active player.
    ///
    /// [CR 724.2]: https://yawgatog.com/resources/magic-rules/#R7242
    pub(crate) scoped_control: Option<(Seat, Seat)>,
    /// The seat the regular turn order continues from, when the last actual turn was extra
    /// or a regular turn was skipped (see [CR 500.7]): "Some effects can give
    /// a player extra turns. They do this by adding the turns directly after the specified
    /// turn." [`State::begin_turn`] sets it.
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    pub(crate) after_extra: Option<Seat>,
    /// The current turn is an extra turn (see [CR 500.7]). [`Turn::after_extra`] also says that a
    /// regular turn was skipped, so it doesn't answer this. [`State::begin_turn`] sets it.
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    pub(crate) extra: bool,
    /// The starting player's first actual turn is still waiting after their opening turn was
    /// skipped, or is the current turn.
    pub(crate) starting_draw_later: bool,
    /// The active player passed priority in their precombat main phase with the stack empty,
    /// and since then no player has taken an action and no creature has been declared as an
    /// attacker ([`Turn::quiet_main`]).
    pub(crate) quiet_main: bool,
}

/// Every field, but the controller and the turn an extra turn follows only where there is
/// one: a turn that is neither controlled nor extra hashes as it did before turns could be,
/// so the benchmark corpora pinned by their hashes still name the same positions.
impl std::hash::Hash for Turn {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        let Turn {
            number,
            active,
            starting_player,
            step,
            priority,
            passes,
            cleanup_check,
            attacked,
            controller,
            scoped_control,
            after_extra,
            // Once a turn has begun, it is extra exactly when there is a turn it follows, which is
            // hashed below.
            extra: _,
            starting_draw_later,
            quiet_main,
        } = *self;
        (number, active, starting_player, step, priority).hash(h);
        (passes, cleanup_check, attacked).hash(h);
        if let Some(controller) = controller {
            controller.hash(h);
        }
        if let Some((controlled, controller)) = scoped_control {
            // Tagged, so that it hashes apart from turn controller and other optional fields.
            (u8::MAX - 2, controlled, controller).hash(h);
        }
        if let Some(regular) = after_extra {
            // Tagged, so that it hashes apart from a controller's seat.
            (u8::MAX, regular).hash(h);
        }
        if starting_draw_later {
            true.hash(h);
        }
        if quiet_main {
            // Tagged, so that it hashes apart from the flag above.
            (u8::MAX - 1).hash(h);
        }
    }
}

impl Turn {
    /// The turn's number: 0 before the first turn.
    #[inline]
    pub fn number(self) -> u16 {
        self.number
    }

    /// The active player (see [CR 102.1](https://yawgatog.com/resources/magic-rules/#R1021)):
    /// "The active player is the player whose turn it is."
    #[inline]
    pub fn active(self) -> Seat {
        self.active
    }

    /// The starting player (see [CR 103.1](https://yawgatog.com/resources/magic-rules/#R1031)):
    /// "The player chosen to take the first turn is the starting player."
    #[inline]
    pub fn starting_player(self) -> Seat {
        self.starting_player
    }

    /// Whether the draw step belongs to the starting player's first turn
    /// (see [CR 103.8a]: "the player who plays first skips the draw step").
    ///
    /// [CR 103.8a]: https://yawgatog.com/resources/magic-rules/#R1038a
    #[inline]
    pub fn is_starting_players_first_turn(self) -> bool {
        debug_assert!(self.number > 0);
        (self.number <= 1 || self.starting_draw_later) && self.active == self.starting_player
    }

    /// Whether an effect gave the active player this turn (see [CR 500.7]): "Some effects can give a
    /// player extra turns."
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    #[inline]
    pub fn is_extra_turn(self) -> bool {
        self.extra
    }

    /// The step or phase the game is in (see CR 500.1).
    #[inline]
    pub fn step(self) -> TurnStep {
        self.step
    }

    /// The player with priority
    /// (see [CR 117.1](https://yawgatog.com/resources/magic-rules/#R1171)): "which player can
    /// take actions at any given time is determined by a system of priority."
    #[inline]
    pub fn priority(self) -> Seat {
        self.priority
    }

    /// How many players have passed in succession
    /// (see [CR 117.4](https://yawgatog.com/resources/magic-rules/#R1174)).
    #[inline]
    pub fn passes(self) -> u8 {
        self.passes
    }

    /// Whether the cleanup step is checking for state-based actions
    /// (see [CR 514.3a](https://yawgatog.com/resources/magic-rules/#R5143a)): if none are
    /// performed, the turn ends instead of a player receiving priority.
    #[inline]
    pub fn cleanup_check(self) -> bool {
        self.cleanup_check
    }

    /// Whether creatures were declared as attackers this combat or its declare blockers step has
    /// begun
    /// (see [CR 508.8](https://yawgatog.com/resources/magic-rules/#R5088)).
    #[inline]
    pub fn attacked(self) -> bool {
        self.attacked
    }

    /// Whether the declare blockers step of the current combat phase has begun
    /// ([`vellum_card::TurnPoint::AfterBlockersDeclared`]). The end of combat step also comes
    /// after a combat without attackers, which has no such step
    /// (see [CR 508.8](https://yawgatog.com/resources/magic-rules/#R5088)).
    pub fn after_blockers_declared(self) -> bool {
        match self.step {
            TurnStep::DeclareBlockers | TurnStep::FirstStrikeDamage | TurnStep::CombatDamage => {
                true
            }
            TurnStep::EndOfCombat => self.attacked,
            TurnStep::Untap
            | TurnStep::Upkeep
            | TurnStep::Draw
            | TurnStep::PrecombatMain
            | TurnStep::BeginningOfCombat
            | TurnStep::DeclareAttackers
            | TurnStep::PostcombatMain
            | TurnStep::End
            | TurnStep::Cleanup => false,
        }
    }

    /// Whether the active player passed priority in their precombat main phase with the stack
    /// empty, and since then no player has taken an action (a spell, an ability, a special
    /// action) and no creature has been declared as an attacker. Their postcombat main phase
    /// then shows them what they already passed on, so a player whose profile says so
    /// ([`crate::profile::Profile::passes_quiet_main`]) passes it without being asked. It stays false
    /// where teams share their turns, because it says nothing of the active player's teammates.
    #[inline]
    pub fn quiet_main(self) -> bool {
        self.quiet_main
    }

    /// The player controlling the active player this turn, if another player does
    /// (see [CR 724.1]): "Some cards allow a player to control another player during that
    /// player's next turn." The active player is still the active player
    /// (see [CR 724.3]): "A player who's being controlled during their turn is still the active
    /// player."
    ///
    /// [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
    /// [CR 724.3]: https://yawgatog.com/resources/magic-rules/#R7243
    #[inline]
    pub fn controller(self) -> Option<Seat> {
        self.controller
    }

    /// Whether any player-controlling effect (turn, combat, or library search) is currently
    /// active.
    #[inline]
    pub fn has_controller(self) -> bool {
        self.controller.is_some() || self.scoped_control.is_some()
    }
}

impl<L: Layout> State<L> {
    /// Names the starting player, whose turn the first will be
    /// (see [CR 103.1](https://yawgatog.com/resources/magic-rules/#R1031)): "The player chosen to
    /// take the first turn is the starting player."
    #[inline]
    pub fn set_starting_player(&mut self, starting: Seat) {
        let starting = self.turn_taker(starting);
        self.turn.starting_player = starting;
        self.turn.active = starting;
    }

    /// The active player of the turn that would begin next, before a replacement can skip it.
    /// See [CR 500.7]: "The most recently created turn will be taken first."
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    pub fn next_turn_player(&self) -> Seat {
        if self.turn.number == 0 && self.turn.after_extra.is_none() {
            return self.turn.starting_player;
        }
        self.effects.next_extra_turn().map_or_else(
            || self.next_turn_after(self.turn.after_extra.unwrap_or(self.turn.active)),
            |(_, extra)| extra.player,
        )
    }

    /// The player whose turn begins next once no extra turn is waiting.
    pub fn next_regular_turn_player(&self) -> Seat {
        if self.turn.number == 0 && self.turn.after_extra.is_none() {
            return self.turn.starting_player;
        }
        self.next_turn_after(self.turn.after_extra.unwrap_or(self.turn.active))
    }

    /// The players of the extra turns that wait, from the one taken first to the one taken last.
    /// See [CR 500.7]: "The most recently created turn will be taken first."
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    pub fn extra_turn_players(&self) -> impl Iterator<Item = Seat> + '_ {
        self.effects.extra_turns().map(|(_, extra)| extra.player)
    }

    /// Consumes the turn that would begin next, without starting it or taking a waiting
    /// player-controlling effect. See [CR 614.10a]: "Anything scheduled for a skipped step,
    /// phase, or turn won't happen." See [CR 724.1b]: "If a turn is skipped, any pending
    /// player-controlling effects wait until the player who would be affected actually takes
    /// a turn."
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    /// [CR 724.1b]: https://yawgatog.com/resources/magic-rules/#R7241b
    pub fn skip_turn(&mut self) {
        let before_first = self.turn.number == 0 && self.turn.after_extra.is_none();
        if before_first || self.effects.take_extra_turn().is_none() {
            self.turn.starting_draw_later |= before_first;
            let last_regular = self.turn.after_extra.unwrap_or(self.turn.active);
            self.turn.after_extra = Some(if before_first {
                self.turn.starting_player
            } else {
                self.next_turn_after(last_regular)
            });
        }
    }

    /// Changes `rule` for every player until the end of the turn that is beginning: "During that
    /// turn, damage can't be prevented" of an extra turn ([`crate::effects::extra_turn`]).
    #[cold]
    #[inline(never)]
    fn change_rule_this_turn(&mut self, source: L::Card, rule: RuleId) -> Result<(), Full> {
        for player in self.players().in_seat_order() {
            self.start_effect(
                source,
                Continuous::Rule(Subject::Player(player), rule),
                Duration::EndOfTurn,
            )?;
        }
        Ok(())
    }

    /// Begins the next turn and returns its active player: the starting player's first
    /// (see [CR 103.8]: "The starting player takes their first turn."), then the extra turn
    /// created last if one is waiting ([`crate::effects::extra_turn`]; see [CR 500.7]: "The most
    /// recently created turn will be taken first."), and otherwise the next player in turn
    /// order after the last turn that was not extra (see [CR 500.7]: "They do this by adding the
    /// turns directly after the specified turn."). The per-turn counts begin again with it: the
    /// decisions offered, the lands each player has played
    /// (see [CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052)), and what the
    /// Trackers store noted of the turn before ([`crate::trackers`]), but for each count `t`
    /// keeps of last turn, which becomes the turn before's. [`Full`] if such a count has no
    /// place in [`crate::Small`], before anything changes.
    ///
    /// A player-controlling effect waiting for the new active player's turn makes its
    /// controller the turn's controller ([`Turn::controller`]), and the control of the turn
    /// before ends (see [CR 724.1]): "This effect applies to the next turn that the affected
    /// player actually takes. The affected player is controlled during the entire turn; the
    /// effect doesn't end until the beginning of the next turn." An extra turn is a turn the
    /// player actually takes, so an effect waiting for them controls it.
    ///
    /// [CR 103.8]: https://yawgatog.com/resources/magic-rules/#R1038
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    /// [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
    #[inline]
    pub fn begin_turn(&mut self, t: &GameTable) -> Result<Seat, Full> {
        let ending = self.turn_team(self.turn.active);
        let mut trackers = self.trackers.next_turn(t, ending)?;
        if self.turn.number > 0 && t.can(Capability::ReadsEntriesSinceTurn) {
            self.note_turn_ended(ending);
        }
        if self.turn.starting_draw_later
            && self.turn.number > 0
            && self.turn.active == self.turn.starting_player
        {
            self.turn.starting_draw_later = false;
        }
        if self.turn.number == 0 && self.turn.after_extra.is_none() {
            self.turn.active = self.turn.starting_player;
            self.turn.extra = false;
        } else {
            let regular = self.turn.after_extra.unwrap_or(self.turn.active);
            if let Some(extra) = self.effects.take_extra_turn() {
                self.turn.after_extra = Some(regular);
                self.turn.extra = true;
                self.turn.active = extra.player;
                if t.can(Capability::BegunExtraTurn) {
                    let team = self.turn_team(extra.player);
                    self.turns_begun.note_extra(team);
                }
                if let Some((source, rule)) = extra.rule {
                    self.change_rule_this_turn(source, rule)?;
                }
                if let Some(of) = extra.trigger {
                    let turn = NonZeroU16::new(self.turn.number + 1);
                    // This trigger carries no objects, so it cannot split a token stack.
                    self.delay_trigger(
                        &mut Sink::off(),
                        of,
                        L::Count::default(),
                        Bitboard::EMPTY,
                        turn,
                    )?;
                }
            } else {
                self.turn.after_extra = None;
                self.turn.extra = false;
                self.turn.active = self.next_turn_after(regular);
                if self.has_departures() {
                    self.pass_departed_turns(t, regular, self.turn.active, &mut trackers)?;
                }
            }
        }
        let controller = (self.effects.take_control(self.turn.active)?)
            .filter(|&controller| controller != self.turn.active || self.shares_turns());
        self.turn.scoped_control = None;
        self.set_turn_controller(controller);
        self.turn.number += 1;
        if t.can(Capability::TurnsBegun) {
            self.note_turn_begun();
        }
        self.turn.quiet_main = false;
        self.budgets.decisions = 0;
        for p in self.players.as_mut_slice() {
            p.lands_played = 0;
        }
        self.trackers = trackers;
        if t.can(Capability::BeganEmptyHanded) {
            self.note_empty_hands(t);
        }
        if t.can(Capability::BeganAsMonarch) {
            self.note_monarch(t);
        }
        let done = self.effects.forget_turn_notes();
        self.settle_ended(done);
        if t.tallies().ranks_last_entries() {
            self.age_first_entries();
        }
        self.forget_used_this_turn();
        if t.can(Capability::FirstCounters) {
            self.forget_counters_put();
        }
        if t.can(Capability::ReadsActivated) {
            self.forget_activated();
        }
        if !(t.rules_of(crate::rule_changes::RuleKind::ActivatesLoyaltyTwice)).is_empty() {
            self.forget_loyalty_again();
        }
        if t.can(Capability::RemembersLastTurnsAttackers) {
            self.begin_remembered_turn();
        }
        if t.can(Capability::AttackedBattle) {
            self.forget_attacked_battles();
        }
        if t.can(Capability::KeepsUnspentMana) {
            self.end_turns_riders(t)?;
        }
        // A static ability that applies during one player's turn (`Condition::TurnOf`),
        // during extra turns (`Condition::IsExtraTurn`), or during the turn its permanent entered (`Condition::EnteredThisTurn`), may
        // begin or stop applying (see [CR 611.3a](https://yawgatog.com/resources/magic-rules/#R6113a)):
        // "A continuous effect generated by a static ability isn't 'locked in'; it applies at
        // any given moment to whatever its text indicates."
        // So may one that reads a count of the turn, which has begun again.
        if self.layer_inputs.contains(Inputs::TURN) || t.tallies().in_layers() {
            self.flags.derived_dirty = true;
        }
        Ok(self.turn.active)
    }

    /// Drops delayed abilities whose stated duration has expired (see CR 603.7b).
    pub fn retain_delayed(&mut self, keep: impl Fn(&DelayedTrigger<L>) -> bool) {
        self.delayed.retain(keep);
    }

    /// Marks each delayed ability `due` accepts as in its last turn, the one under way: one
    /// that lasts "until the end of your next turn", as that turn begins (see CR 611.2a).
    pub fn begin_last_delayed_turn(&mut self, due: impl Fn(&DelayedTrigger<L>) -> bool) {
        let turn = NonZeroU16::new(self.turn.number);
        for delayed in self.delayed.as_mut_slice() {
            if due(delayed) {
                delayed.turn = turn;
            }
        }
    }

    /// The name of the card that made the delayed ability at `index` of [`State::delayed`].
    pub fn delayed_card(&self, t: &GameTable, index: L::Index) -> &'static str {
        t.def(self.delayed()[Into::<usize>::into(index)].of.card)
            .name
    }

    /// Removes the delayed ability at `index` of [`State::delayed`], one that triggered once
    /// and is done (see CR 603.7b), or one that a player paid to stop (see CR 116.2c).
    pub fn remove_delayed(&mut self, index: usize) {
        self.delayed.remove(index);
    }

    /// The player who learns what `player` learns, besides them: the player controlling them
    /// this turn, if one does (see [CR 724.4]): "If information about an object in the game would
    /// be visible to the player being controlled, it's visible to both that player and the
    /// controller of the player." Each mutator by which a player comes to know a card tells
    /// this player too, so that [`State::knows`] stays one bit test, and what the controller
    /// learned stays known after the turn.
    ///
    /// [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    #[inline]
    pub fn sharer(&self, player: Seat) -> Option<Seat> {
        if let Some((controlled, controller)) = self.turn.scoped_control
            && self.takes_turn_with(player, controlled)
        {
            return Some(controller);
        }
        self.turn.controller.filter(|_| self.is_active(player))
    }

    /// The player who answers a decision that belongs to `player`: the player controlling
    /// them this turn, or `player` themselves (see [CR 724.5]): "While controlling another
    /// player, a player makes all choices and decisions the controlled player is allowed to
    /// make or is told to make by the rules or by any objects." Only the active player is
    /// ever controlled ([`Turn::controller`]), with their teammates where teams share their turns
    /// (see CR 805.8), and a controller still makes their own decisions (see [CR 724.8]). Control for part of a resolution goes first
    /// ([`State::begin_scoped_control`]), and may be of any player.
    ///
    /// [CR 724.5]: https://yawgatog.com/resources/magic-rules/#R7245
    /// [CR 724.8]: https://yawgatog.com/resources/magic-rules/#R7248
    ///
    /// A decision that belongs to a player who has left the game is answered by the next
    /// player in turn order still in it (see [CR 800.4h]): "If a rule requires a player who
    /// has left the game to make a choice, the next player in turn order makes that choice."
    ///
    /// [CR 800.4h]: https://yawgatog.com/resources/magic-rules/#R8004h
    #[inline]
    pub fn decider(&self, player: Seat) -> Seat {
        let player = if self.has_departures() {
            self.still_in_game(player)
        } else {
            player
        };
        if let Some((controlled, controller)) = self.turn.scoped_control
            && self.takes_turn_with(player, controlled)
        {
            return controller;
        }
        match self.turn.controller {
            Some(controller) if self.is_active(player) => controller,
            _ => player,
        }
    }

    /// Begins a step or phase, the active player to receive priority in it
    /// (see [CR 117.3a](https://yawgatog.com/resources/magic-rules/#R1173a)): "The active player
    /// receives priority at the beginning of most steps and phases, after any turn-based
    /// actions (such as drawing a card during the draw step; see rule 703) have been dealt
    /// with".
    #[inline]
    #[must_use]
    pub fn begin_step(&mut self, step: TurnStep) -> Event<L> {
        self.turn.step = step;
        if step == TurnStep::BeginningOfCombat {
            self.begin_combat_control();
        }
        // A static ability that applies during one step (`Condition::During`) may begin or stop
        // applying, as one that applies during one player's turn does in `begin_turn`.
        if self.layer_inputs.contains(Inputs::STEP) {
            self.flags.derived_dirty = true;
        }
        // A new step is not an action: a quiet precombat main phase stays quiet through it.
        let quiet = self.turn.quiet_main;
        self.give_priority(self.turn.active);
        self.turn.quiet_main = quiet;
        Event::StepBegins {
            turn: self.turn.number,
            step,
            active: self.turn.active,
        }
    }

    /// Gives a player priority, with no player having passed since
    /// (see [CR 117.3c](https://yawgatog.com/resources/magic-rules/#R1173c)): "If a player has
    /// priority when they cast a spell, activate an ability, or take a special action, that
    /// player receives priority afterward."
    ///
    /// A player who has left the game receives none: the next player in turn order still in
    /// the game does (see [CR 800.4j]): "If the active player would receive priority, instead
    /// the next player in turn order receives priority".
    ///
    /// Where teams share their turns, a team has priority and not one player (see [CR 805.5]), and it
    /// is asked from its primary player on, also after a teammate has acted.
    ///
    /// [CR 800.4j]: https://yawgatog.com/resources/magic-rules/#R8004j
    /// [CR 805.5]: https://yawgatog.com/resources/magic-rules/#R8055
    #[inline]
    pub fn give_priority(&mut self, player: Seat) {
        let player = self.turn_taker(player);
        self.turn.priority = if self.has_departures() {
            self.still_in_game(player)
        } else {
            player
        };
        self.turn.passes = 0;
        // A player receives priority this way after an action or a resolution, so the main
        // phase is no longer quiet (`Turn::quiet_main`). See CR 117.3c: "If a player has
        // priority when they cast a spell, activate an ability, or take a special action,
        // that player receives priority afterward."
        self.turn.quiet_main = false;
    }

    /// `player` if they are still in the game, or else the next player in turn order who is.
    #[cold]
    #[inline(never)]
    fn still_in_game(&self, player: Seat) -> Seat {
        if self.players().contains(player) {
            player
        } else {
            self.next_player(player)
        }
    }

    /// The player with priority passes it, and whether every player has now passed in
    /// succession (see [CR 117.3d](https://yawgatog.com/resources/magic-rules/#R1173d)): "If a
    /// player has priority and chooses not to take any actions, that player passes. ... the
    /// next player in turn order receives priority." Once all have passed, priority stays
    /// where it is for the rules to resolve the stack's top or end the step
    /// (see [CR 117.4](https://yawgatog.com/resources/magic-rules/#R1174)).
    ///
    /// Where teams share their turns, the next member of the same team is asked, and after the last
    /// one the next team's primary player ([`State::next_player`]).
    #[inline]
    pub fn pass_priority(&mut self) -> bool {
        if self.turn.step == TurnStep::PrecombatMain
            && self.turn.priority == self.turn.active
            && self.stack.is_empty()
            && !self.shares_turns()
        {
            self.turn.quiet_main = true;
        }
        self.turn.passes += 1;
        if u32::from(self.turn.passes) < self.players().count() {
            self.turn.priority = self.next_player(self.turn.priority);
            return false;
        }
        true
    }

    /// Stops counting the pass of `player`, who is about to leave the game, if they are one of
    /// those who passed in succession before the player who has priority now. The count is
    /// compared with the number of players still in the game (see [CR 117.4]): "If all players
    /// pass in succession", so a pass of a player who left would stand for one of a player who
    /// has not passed.
    ///
    /// [CR 117.4]: https://yawgatog.com/resources/magic-rules/#R1174
    #[cold]
    #[inline(never)]
    pub fn forget_pass_of(&mut self, player: Seat) {
        let mut at = player;
        for _ in 0..self.turn.passes {
            at = self.next_player(at);
            if at == self.turn.priority {
                self.turn.passes -= 1;
                return;
            }
        }
    }

    /// Forgets the passes made in succession, priority staying where it is: something
    /// happened between them (see [CR 117.4](https://yawgatog.com/resources/magic-rules/#R1174):
    /// "all players pass in succession (that is, if all players pass without taking any
    /// actions in between passing)").
    #[inline]
    pub fn reset_passes(&mut self) {
        self.turn.passes = 0;
        self.turn.quiet_main = false;
    }

    /// The declare blockers step begins. This combat has had attackers, also if they were all put
    /// onto the battlefield attacking and have left since
    /// (see [CR 508.8](https://yawgatog.com/resources/magic-rules/#R5088)).
    /// [`State::end_combat`] forgets it.
    #[inline]
    pub fn begin_blockers_step(&mut self) {
        self.turn.attacked = true;
    }

    /// The active player has declared `attackers`, each made an attacking creature already
    /// ([`State::declare_attacker`]), and the declaration is whole
    /// (see [CR 508.1](https://yawgatog.com/resources/magic-rules/#R5081)). The combat's later
    /// steps then happen even if none is attacking any more
    /// (see [CR 508.8](https://yawgatog.com/resources/magic-rules/#R5088)): "If no creatures are
    /// declared as attackers or put onto the battlefield attacking, skip the declare blockers
    /// and combat damage steps." [`State::end_combat`] forgets it.
    #[inline]
    #[must_use]
    pub fn declare_attack(&mut self, attackers: Permanents<L>) -> Event<L> {
        self.turn.attacked = true;
        self.turn.quiet_main = false;
        Event::Attack {
            player: self.turn.active,
            attackers: attackers.slots(),
        }
    }

    /// Whether the cleanup step is checking for state-based actions and waiting triggers
    /// (see [CR 514.3a](https://yawgatog.com/resources/magic-rules/#R5143a)): "the game checks to
    /// see if any state-based actions would be performed and/or any triggered abilities are
    /// waiting to be put onto the stack ... If so, ... the active player gets priority."
    #[inline]
    pub fn set_cleanup_check(&mut self, checking: bool) {
        self.turn.cleanup_check = checking;
    }

    /// The counters toward the profile's budgets (architecture §12.3).
    #[inline]
    pub fn budgets(&self) -> Budgets {
        self.budgets
    }

    /// Whether this turn has used up its decisions, for the seats dealt into the game
    /// ([`crate::profile::Limits::decisions_for`]).
    #[inline]
    pub fn decisions_spent(&self) -> bool {
        let seats = self.seating.seated().count();
        self.budgets.decisions >= self.profile.limits.decisions_for(seats)
    }

    /// Counts a decision made this turn, offered or answered silently; [`State::begin_turn`]
    /// begins the count again.
    #[inline]
    pub fn count_decision(&mut self) {
        self.budgets.decisions += 1;
    }

    /// Counts a state-based check that performed something, and returns how many in a row
    /// have (see [CR 704.3](https://yawgatog.com/resources/magic-rules/#R7043): "If any
    /// state-based actions are performed as a result of a check, the check is repeated").
    #[inline]
    pub fn count_state_based_check(&mut self) -> u8 {
        self.budgets.state_based_iterations += 1;
        self.budgets.state_based_iterations
    }

    /// How many state-based checks in a row have performed something
    /// ([`State::count_state_based_check`]).
    #[inline]
    pub fn state_based_checks(&self) -> u8 {
        self.budgets.state_based_iterations
    }

    /// A state-based check performed nothing: none in a row has.
    #[inline]
    pub fn reset_state_based_checks(&mut self) {
        self.budgets.state_based_iterations = 0;
    }

    /// Ends the game (see [CR 104.1](https://yawgatog.com/resources/magic-rules/#R1041): "A game
    /// ends immediately when a player wins, when the game is a draw, or when the game is
    /// restarted."), or gives it up as stalled. It returns no event: the rules announce a
    /// win or a loss to each player with its cause, and a stall is not something that
    /// happened in the game. A stall takes the place of an outcome already there, since the
    /// state that ran out of a capacity is abandoned for its wider copy (the crate's
    /// contract, "Mutators").
    #[inline]
    pub fn end_game(&mut self, outcome: Outcome) {
        self.outcome = Some(outcome);
    }
}
