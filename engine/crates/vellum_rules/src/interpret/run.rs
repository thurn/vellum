//! Carrying out effect data's instructions. [`Run`] holds one resolution's game and what it
//! keeps between instructions, [`Run::carry_out`] carries out one instruction, and
//! [`instructions`] is the table of every instruction's arm.
//!
//! Implements: CR 400.7j

use vellum_card::effect::NextTime;
use vellum_card::{Amount, ChosenKind, Effect, KeywordEffect, Objects, Players};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::fired_together::FiredTogether;
use vellum_kernel::reference::Permanents;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::casting::payment::{self, Given};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::may;
use crate::interpret::scene::{Known, Outcome, Putter, Registers, Scene};
use crate::layout::{Layout, Queue, Table, TargetRow};
use crate::resolution::Resolution;
use crate::state::{
    AbilityRef, PendingTrigger, StackItem, State, TARGETS, TargetPlaces, TriggeredAbility, Zone,
    ZoneKey, placed,
};
use crate::table::Capability;

mod at_once;
pub(crate) mod choices;
pub(in crate::interpret) use choices::exile_times;
mod dealing;
mod discarded;
mod each_object;
mod each_player_may;
mod each_search;
mod exchanged;
mod exiled;
mod exiled_source;
mod first_to_pay;
mod instructions;
mod kept;
mod paid;
mod power_before;
mod resources;
mod rolls;
mod stayed;
pub(crate) use choices::no_primitive;

/// One resolution of an ability written as data: the game, what is resolving in it, and
/// what it keeps between instructions.
pub struct Run<'c, 'a, L: Layout> {
    game: &'c mut Game<'a, L>,
    resolving: &'c mut Resolution<'a, L>,
    subject: PendingTrigger<L>,
    pub(crate) registers: Registers<L>,
}

impl<'c, 'a, L: Layout> Run<'c, 'a, L> {
    /// Begins resolving the ability `resolving` is of, in `game`.
    pub fn new(game: &'c mut Game<'a, L>, resolving: &'c mut Resolution<'a, L>) -> Self {
        let legal = resolving.legal.clone();
        let entry = &resolving.entry;
        let (ability, controller) = match entry.item {
            StackItem::Triggered { of, .. } => (of.ability, of.controller),
            StackItem::Activated { of, .. } => (TriggeredAbility::of(of.ability), of.controller),
            StackItem::Spell { controller, .. } => (TriggeredAbility::default(), controller.into()),
        };
        let mut subject = PendingTrigger {
            of: AbilityRef {
                source: entry.object(),
                card: entry.card(),
                face: entry.face(),
                ability,
                controller,
            },
            // An activated ability's subject carries what its cost took (`Scene::paid_object`).
            info: (entry.info().copied()).unwrap_or_else(|| entry.paid_info(resolving.ability)),
            words: None,
            batch: Default::default(),
        };
        if game.table.can(Capability::CountsResolutions)
            && matches!(entry.item, StackItem::Activated { .. })
            && resolving.ability.counts_resolutions()
        {
            subject.info.amount = activated_resolutions(game.state, &subject);
        }
        let chosen = if game.table.can(Capability::SecretChoices) {
            choices::revealed(game.table, entry)
        } else {
            None
        };
        // The counters an activated ability's cost removed, where the card leaves their number
        // open, are the X its entry keeps ([`vellum_card::cost::Removed`]).
        let counters_paid = match entry.item {
            StackItem::Activated { .. } => entry.x,
            StackItem::Triggered { .. } | StackItem::Spell { .. } => L::Count::from(0_u8),
        };
        // Read now, while each targeted ability is still on the stack (see CR 608.2h).
        let ability_controllers =
            super::scene::ability_controllers(game.state, entry.targets.as_slice(), &legal);
        Run {
            game,
            resolving,
            subject,
            registers: Registers {
                legal,
                ability_controllers,
                chosen,
                counters_paid,
                ..Registers::default()
            },
        }
    }

    /// Makes `player` "that player" for the instructions from here on.
    pub(crate) fn set_that_player(&mut self, player: Seat) {
        self.registers.that_player = Some(player);
    }

    /// The same run with `player` as "that player": the player a replacement of draws runs
    /// its instructions for, who would have drawn.
    pub(crate) fn for_player(mut self, player: Seat) -> Self {
        self.registers.that_player = Some(player);
        self
    }

    /// Carries out `effect` with each owner putting their own cards
    /// ([`Effect::OwnersPut`](vellum_card::Effect::OwnersPut)).
    pub(crate) fn by_owners(&mut self, effect: &'static Effect) -> Result<Outcome<L>, Stop> {
        let outer = core::mem::replace(&mut self.registers.putter, Putter::Owners);
        let done = self.carry_out(effect);
        self.registers.putter = outer;
        done?;
        Ok(self.registers.outcome)
    }

    /// Who puts the cards that enter the battlefield.
    pub(crate) fn putter(&self) -> Putter {
        self.registers.putter
    }

    /// The count `amount` says for `player`, who is "that player" in it: "each player sacrifices
    /// half the non-God creatures they control".
    pub(crate) fn count_for(&mut self, player: Seat, amount: Amount) -> Result<u32, Full> {
        let outer = self.registers.that_player.replace(player);
        let count = self.scene().count_amount(amount);
        self.registers.that_player = outer;
        count
    }

    /// The amount `amount` says for `player`, who is "that player" in it: "damage to each player
    /// equal to the number of nonbasic lands that player controls".
    pub(crate) fn amount_for(&mut self, player: Seat, amount: Amount) -> Result<L::Count, Full> {
        let outer = self.registers.that_player.replace(player);
        let amount = self.scene().amount(amount);
        self.registers.that_player = outer;
        amount
    }

    /// The amount `amount` says for the permanent in `slot`, which is [`Objects::Each`] in it
    /// ([`Amount::OfEach`]): "put a number of +1/+1 counters on that creature equal to the
    /// difference". One token of a stack is read, as each gets that many.
    pub(crate) fn amount_of_each(
        &mut self,
        slot: L::Slot,
        amount: Amount,
    ) -> Result<L::Count, Full> {
        let outer = self.registers.each.replace(slot);
        let outer_is_one = std::mem::replace(&mut self.registers.each_is_one, true);
        let amount = self.scene().amount(amount);
        self.registers.each = outer;
        self.registers.each_is_one = outer_is_one;
        amount
    }

    /// The same run knowing of the targets at the places `noted` what `known` says, from before
    /// earlier instructions of the effect that this run did not carry out.
    pub(in crate::interpret) fn knowing(
        mut self,
        noted: TargetPlaces<L>,
        known: L::TargetRow<Known<L>, TARGETS>,
    ) -> Self {
        self.registers.noted = noted;
        self.registers.known = known;
        self
    }

    /// "You": the controller of the spell or ability.
    pub(crate) fn you(&self) -> Seat {
        self.subject.of.controller.seat()
    }

    /// The player performing the current instruction: "that player" inside
    /// [`Effect::ForEachPlayer`] or a draw replacement, and otherwise [`Run::you`]. An
    /// instruction that takes a card out of a shared library or graveyard names this player
    /// as its taker unless it names another.
    pub(crate) fn taker(&self) -> Seat {
        self.registers.that_player.unwrap_or_else(|| self.you())
    }

    /// The game the ability resolves in, to change.
    pub(crate) fn game(&mut self) -> &mut Game<'a, L> {
        &mut *self.game
    }

    /// Records for [`vellum_card::Condition::SearchedLibraryThisWay`] that a search looked
    /// through a library.
    pub(crate) fn note_library_searched(&mut self) {
        self.registers.searched_library = true;
    }

    /// The game and the resolution, for a library function that asks.
    pub(crate) fn resolving(&mut self) -> (&mut Game<'a, L>, &mut Resolution<'a, L>) {
        (&mut *self.game, &mut *self.resolving)
    }

    /// Keeps `value` as what this resolution chose, for the instructions after the one that
    /// chose it ([`vellum_card::Condition::HasChosenName`]).
    pub(crate) fn remember_chosen(&mut self, value: ChosenValue<L>) {
        self.registers.keep_chosen(value);
    }

    /// Clears this resolution's remembered choice when a choice instruction finds no legal option.
    pub(crate) fn clear_chosen(&mut self) {
        self.registers.chosen = None;
    }

    /// The value this resolution chose last, for an instruction that chooses others in its own
    /// loop and then puts it back with [`Run::restore_chosen`].
    pub(crate) fn chosen_value(&self) -> Option<ChosenValue<L>> {
        self.registers.chosen
    }

    /// Puts back what [`Run::chosen_value`] returned.
    pub(crate) fn restore_chosen(&mut self, value: Option<ChosenValue<L>>) {
        self.registers.chosen = value;
    }

    /// The number of the card name this resolution chose ([`ChosenValue::number`]), or of "a
    /// name no card of the game has" when it chose none, for a delayed ability it makes to keep
    /// ([`vellum_card::Trigger::with_the_chosen_name`]).
    pub(crate) fn chosen_name_number(&self) -> u8 {
        self.registers
            .chosen
            .filter(|value| value.kind() == ChosenKind::CardName)
            .unwrap_or(ChosenValue::Name(None))
            .number()
    }

    /// Records that the controller of a resolving triggered ability that says "Do this only
    /// once each turn" ([`vellum_card::Ability::do_only_once_each_turn`]) took its action: they
    /// answered yes to its optional instruction, or paid its optional cost. Called wherever an
    /// optional instruction or cost is taken; does nothing for any other spell or ability, and
    /// costs a game without such an ability one capability test.
    #[inline]
    pub(crate) fn took_optional_action(&mut self) -> Result<(), Full> {
        if self
            .game
            .table
            .can(crate::table::Capability::AbilityUsedThisTurn)
            && matches!(self.resolving.entry.item, StackItem::Triggered { .. })
            && crate::stack::trigger::ability(self.game.table, &self.subject.of).limit()
                == vellum_card::Limit::DoOnceEachTurn
        {
            crate::stack::trigger::took_action_once(self.game.state, &self.subject.of)?;
        }
        Ok(())
    }

    /// Whether the resolving triggered ability says "Do this only once each turn"
    /// ([`vellum_card::Ability::do_only_once_each_turn`]) and its controller has already taken
    /// its action this turn, so its optional action or cost is not offered and counts as
    /// declined. Two such abilities that triggered on one event are both on the stack before
    /// either resolves; once the first is taken, the second may not do it again, since the
    /// action may be taken "only once each turn" (see CR 603.2h). The oracle `XMage` resolves it the same
    /// way.
    #[inline]
    pub(crate) fn optional_action_taken_already(&self) -> bool {
        self.game
            .table
            .can(crate::table::Capability::AbilityUsedThisTurn)
            && matches!(self.resolving.entry.item, StackItem::Triggered { .. })
            && crate::stack::trigger::ability(self.game.table, &self.subject.of).limit()
                == vellum_card::Limit::DoOnceEachTurn
            && !crate::stack::trigger::action_not_taken(self.game.state, &self.subject.of)
    }

    /// What is resolving, to read.
    pub(crate) fn resolution(&self) -> &Resolution<'a, L> {
        &*self.resolving
    }

    /// Makes the permanent in `slot` what the resolving triggered ability triggered on.
    pub(crate) fn set_triggered_on(&mut self, slot: L::Slot) {
        let permanent = self.game.state.object_ref(slot);
        if let StackItem::Triggered { info, .. } = &mut self.resolving.entry.item {
            info.object = Some(permanent);
            // What the instructions' expressions read.
            self.subject.info.object = Some(permanent);
        }
    }

    /// The state as it is now, to read.
    pub(crate) fn state(&self) -> &State<L> {
        self.game.state
    }

    /// Keeps the result of one die just rolled for [`vellum_card::Amount::DieResult`].
    pub(crate) fn keep_die_result(&mut self, result: i64) {
        self.registers.die_result = Some(result);
    }

    /// The outcome of the instruction carried out last, for a keyword's instruction that
    /// ends by carrying out another.
    pub(crate) fn outcome(&self) -> Outcome<L> {
        self.registers.outcome
    }

    /// Keeps `outcome` as what the instruction carried out last did, for one that carries out
    /// others several times and names what all of them did.
    pub(in crate::interpret) fn set_outcome(&mut self, outcome: Outcome<L>) {
        self.registers.outcome = outcome;
    }

    /// Whether the outcome carried into this instruction came from a hidden pick.
    pub(crate) fn outcome_hidden(&self) -> bool {
        self.registers.outcome.hidden
    }

    /// A snapshot of the objects in game order, for instructions that act on each separately.
    pub(crate) fn in_game_order(
        &self,
        objects: Bitboard<L::Slot>,
    ) -> Result<L::Queue<L::Slot, 128>, Full> {
        self.game.state.in_game_order(self.game.table, objects)
    }

    /// Keeps `objects` as what a choice of "any number of" them took, in the order the player
    /// chose them ([`Run::in_picked_order`]).
    pub(crate) fn picked(&mut self, objects: Vec<L::Slot>) {
        self.registers.picked = objects;
    }

    /// `objects` in the order the last choice of any number of objects took them, or in game order
    /// where that choice did not take them all.
    pub(crate) fn in_picked_order(&self, objects: Bitboard<L::Slot>) -> Result<Vec<L::Slot>, Full> {
        let picked: Vec<_> = (self.registers.picked.iter().copied())
            .filter(|&slot| objects.contains(slot))
            .collect();
        if picked.iter().copied().collect::<Bitboard<_>>() == objects {
            return Ok(picked);
        }
        Ok(self.in_game_order(objects)?.iter().copied().collect())
    }

    /// What the ability's expressions are read against, as the game is now.
    pub fn scene(&self) -> Scene<'_, L> {
        let entry = &self.resolving.entry;
        Scene {
            s: self.game.state,
            t: self.game.table,
            subject: &self.subject,
            costs: match entry.item {
                StackItem::Spell { costs, .. } => Some(costs),
                StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
            },
            x: entry.x,
            targets: entry.targets.as_slice(),
            registers: &self.registers,
            words: match entry.item {
                StackItem::Spell { .. } => crate::state::READ_NOW,
                StackItem::Activated { .. } | StackItem::Triggered { .. } => entry.words,
            },
            direct_words: self.resolving.direct_words,
        }
    }

    /// Carries out one instruction, or each of several in order
    /// ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of
    /// the spell or ability follows its instructions in the order written." The outcome is
    /// what the instruction after reads, and the events of an instruction that acts on
    /// several objects at once are kept together in the sink ([`instructions::at_once`]).
    pub fn carry_out(&mut self, effect: &'static Effect) -> Flow {
        // For the bar of a library entry: one hand-written scenario carries it out.
        crate::coverage::hit(effect);
        let together = self.game.sink.records() && instructions::at_once(effect);
        if together {
            self.game.sink.together();
        }
        // What an instruction does at once is one event to an ability that says "one or more".
        self.game.state.end_event();
        // An instruction before may have changed what continuous effects read, as exiling a
        // card a static ability counts does, and this one reads what they give (see CR 611.3a).
        layers::refresh(self.game.state, self.game.table, self.game.sink)?;
        let outcome = self.instruction(effect);
        self.game.state.end_event();
        if together {
            self.game.sink.apart();
        }
        self.registers.outcome = outcome?;
        if self.game.table.can(Capability::ReadsSourceStats) {
            self.forget_source_that_stayed();
        }
        Ok(())
    }

    /// Has the event in progress go on through what each player does of `effect`, if it is one
    /// action they take at the same time (see CR 101.4) and the game has an ability that asks.
    /// Returns what [`Run::release_event`] takes.
    fn hold_event(&mut self, effect: &'static Effect) -> Option<bool> {
        let heard = self.game.table.listens_anywhere();
        (heard.intersects(FiredTogether::<L>::KINDS)
            && (matches!(
                effect,
                Effect::Tap(_)
                    | Effect::Keyword(KeywordEffect::NextTime(NextTime::TapAndSkipUntapOf { .. }))
            ) || instructions::at_once(effect)))
        .then(|| self.game.state.hold_event(true))
    }

    /// Ends what [`Run::hold_event`] began.
    fn release_event(&mut self, held: Option<bool>) {
        if let Some(outer) = held {
            self.game.state.hold_event(outer);
            self.game.state.end_event();
        }
    }

    /// Keeps the excess damage an instruction dealt to each permanent for the instructions after
    /// it ([`vellum_card::Amount::ExcessDamage`]).
    pub(crate) fn dealt_excess(&mut self, excess: Vec<(L::Slot, L::Count)>) {
        self.registers.excess = excess;
    }

    /// Notes the players the instruction being carried out dealt damage to: for the rest of the
    /// resolution that there was one ([`vellum_card::Condition::DealtDamageToPlayer`]), and
    /// until the next instruction to deal damage who they are
    /// ([`vellum_card::Players::DamagedThisWay`]).
    pub(crate) fn dealt_to_players(&mut self, players: PlayerSet) {
        self.registers.player_damaged |= !players.is_empty();
        self.registers.damaged_players = players;
    }

    /// Marks the instruction just carried out as done though it moved nothing, for what the
    /// player chose to do and an effect then replaced ([`vellum_card::Condition::Did`]).
    pub(crate) fn count_as_done(&mut self) {
        self.registers.outcome.did = true;
    }

    /// What "if they do" reads after an [`Effect::Unless`]: whether its cost was paid, not
    /// whether the effect that a no lets happen did anything.
    pub(crate) fn paid_instead(&mut self, paid: bool) {
        self.registers.outcome.did = paid;
        self.registers.paid_instead = paid;
    }

    /// Carries out the effect an [`Effect::If`], [`Effect::May`] or [`Effect::Unless`] came
    /// to, whose outcome is then its own; one that came to nothing did nothing.
    pub(crate) fn carry_out_or_nothing(&mut self, effect: Option<&'static Effect>) -> Flow {
        let Some(effect) = effect else {
            self.registers.outcome = Outcome::NOTHING;
            return Ok(());
        };
        self.carry_out(effect)
    }

    /// Carries out `effect` as though the instruction before it had come to `before`, whose
    /// objects are then "those" in it: for an instruction that runs another on what it found.
    pub(crate) fn carry_out_after(&mut self, before: Outcome<L>, effect: &'static Effect) -> Flow {
        self.registers.outcome = before;
        self.carry_out(effect)
    }

    /// Carries out `effects` in order as though the instruction before the first had come to
    /// `before`, and comes to the outcome of the last, or to `before` with none: a results
    /// table's row run with the die's result ([`vellum_card::Effect::RollDie`]).
    pub(crate) fn carry_out_sequence_after(
        &mut self,
        before: Outcome<L>,
        effects: &'static [Effect],
    ) -> Result<Outcome<L>, Stop> {
        self.registers.outcome = before;
        for effect in effects {
            self.carry_out(effect)?;
        }
        Ok(self.registers.outcome)
    }

    /// Carries out `effect` for each of `players` in turn order (CR 101.4), each of them
    /// "that player" in it. Each begins from what the instruction before this one did, and
    /// the outcome is every player's together, as is who controlled what it moved.
    ///
    /// One action each of them takes is one event
    /// ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "If multiple
    /// players would make choices and/or take actions at the same time, the active player
    /// ... makes any choices required, then the next player in turn order ... Then the
    /// actions happen simultaneously." Its events are kept as one group, though the engine
    /// has each player act in turn. An effect of several steps is carried out whole for each
    /// player, so its events are grouped a step and a player at a time.
    ///
    /// `starting_with_you` is the card's own order, which goes before the rule's (see CR 101.1).
    pub(super) fn for_each_player(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    ) -> Flow {
        if let Effect::Unless {
            effect: consequence,
            player: payer,
            cost,
        } = *effect
            && let Some(given) = Given::of(cost)
            && (matches!(given, Given::Sacrifice(..))
                || self.in_turn_order(players).nth(1).is_some())
        {
            return self.for_each_player_unless(players, consequence, payer, given);
        }
        if let Effect::May {
            player: Players::ThatPlayer,
            effect: offered,
        } = *effect
            && may::asks_plainly(offered)
        {
            return self.for_each_player_may(players, starting_with_you, offered);
        }
        if let Some(enters) = each_search::enters(effect)
            && (enters.one_under_you || self.in_turn_order(players).nth(1).is_some())
        {
            return self.search_together(players, starting_with_you, effect, enters);
        }
        let together = self.game.sink.records() && instructions::at_once(effect);
        if together {
            self.game.sink.together();
        }
        let held = self.hold_event(effect);
        let done = self.each_player_in_turn(players, starting_with_you, effect);
        self.release_event(held);
        if together {
            self.game.sink.apart();
        }
        done
    }

    /// Carries out `for_each_player(players, unless(consequence, payer, given))` by collecting
    /// every player's choices in turn order against the same game: what they give, or, giving
    /// nothing, the cards they discard to a `consequence` that is a discard. Then everything
    /// chosen is sacrificed and discarded at once, and any other `consequence` is applied for
    /// each player who gave nothing (CR 101.4).
    #[cold]
    #[inline(never)]
    fn for_each_player_unless(
        &mut self,
        players: Players,
        consequence: &'static Effect,
        payer: Players,
        given: Given,
    ) -> Flow {
        let (before, outer) = (self.registers.outcome, self.registers.that_player);
        layers::refresh(self.game.state, self.game.table, self.game.sink)?;
        let (mut chosen, mut suffered) = (Bitboard::EMPTY, Bitboard::EMPTY);
        let mut unpaid = crate::PlayerSet::NOBODY;
        for player in self.in_turn_order(players) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            let theirs = match self.one(payer) {
                Some(payer) => given.choose(self, consequence, payer, chosen | suffered)?,
                None => None,
            };
            if let Some(theirs) = theirs {
                chosen |= theirs;
            } else if let Some(theirs) =
                payment::choose_consequence(self, consequence, player, chosen | suffered)?
            {
                suffered |= theirs;
            } else {
                unpaid.insert(player);
            }
        }
        let together = self.game.sink.records() && instructions::at_once(consequence);
        if together {
            self.game.sink.together();
        }
        let held = self.hold_event(consequence);
        let done = self.apply_unless(before, chosen, suffered, unpaid, consequence);
        self.release_event(held);
        if together {
            self.game.sink.apart();
        }
        self.registers.that_player = outer;
        done
    }

    /// What [`Run::for_each_player_unless`] does once every choice is made: the outcome is the
    /// consequence's alone, the cards `suffered` and what it did for each player of `unpaid`.
    fn apply_unless(
        &mut self,
        before: Outcome<L>,
        chosen: Bitboard<L::Slot>,
        suffered: Bitboard<L::Slot>,
        unpaid: crate::PlayerSet,
        consequence: &'static Effect,
    ) -> Flow {
        // The cards chosen pay; those suffered are the effect's discards.
        crate::actions::discard::run_as_cost(self, chosen, |run| {
            payment::give_up(run, chosen | suffered)
        })?;
        let mut together = Outcome::acted_on(self.state(), suffered);
        let mut controlled = self.registers.controlled.clone();
        for player in self.game.state.players_in_turn_order(unpaid) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            self.carry_out(consequence)?;
            together = together.with(self.registers.outcome)?;
            let theirs = &self.registers.controlled;
            controlled = Table::from_fn(|player| controlled[player] | theirs[player]);
        }
        self.registers.outcome = together;
        self.registers.controlled = controlled;
        Ok(())
    }

    /// The player who begins the turns of an [`Effect::ForEachPlayer`].
    fn first_of(&self, starting_with_you: bool) -> Seat {
        if starting_with_you {
            self.you()
        } else {
            self.state().turn().active()
        }
    }

    fn each_player_in_turn(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    ) -> Flow {
        if let Some(condition) = choices::loss_condition(effect) {
            return self.lose_together(players, condition);
        }
        let who = self.scene().players(players);
        self.each_of(self.first_of(starting_with_you), who, effect)
    }

    /// Carries out `effect` for each player of `who` in turn order from `first`.
    #[inline]
    fn each_of(&mut self, first: Seat, who: crate::PlayerSet, effect: &'static Effect) -> Flow {
        let (before, outer) = (self.registers.outcome, self.registers.that_player);
        let mut together = Outcome::NOTHING;
        let mut controlled = self.registers.controlled.clone();
        let mut damaged = crate::PlayerSet::NOBODY;
        for player in self.state().players_in_turn_order_from(first, who) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            self.registers.damaged_players = crate::PlayerSet::NOBODY;
            self.carry_out(effect)?;
            damaged = damaged.union(self.registers.damaged_players);
            together = together.with(self.registers.outcome)?;
            let theirs = &self.registers.controlled;
            controlled = Table::from_fn(|player| controlled[player] | theirs[player]);
        }
        self.registers.that_player = outer;
        self.registers.outcome = together;
        self.registers.controlled = controlled;
        self.registers.damaged_players = damaged;
        Ok(())
    }

    /// Records each owner's shuffled count from [`vellum_card::Effect::ShuffleTogether`]
    /// for [`vellum_card::Amount::ShuffledFor`].
    pub(crate) fn set_shuffled_for(&mut self, counts: crate::layout::PerPlayer<L, L::Count>) {
        self.registers.shuffled_for = counts;
    }

    /// Keeps what each player paid to a [`vellum_card::PlayersEffect::PayLifeInTurns`] for
    /// [`vellum_card::Amount::LifePaidThisWayBy`].
    pub(crate) fn keep_life_paid(&mut self, paid: crate::layout::PerPlayer<L, L::Count>) {
        self.registers.life_paid = Some(Box::new(paid));
    }

    /// The players `players` names, in the order they act (CR 101.4).
    pub(crate) fn in_turn_order(
        &self,
        players: Players,
    ) -> impl Iterator<Item = Seat> + Clone + use<L> {
        let who = self.scene().players(players);
        self.game.state.players_in_turn_order(who)
    }

    /// The one player who makes a choice the effect offers `players`.
    pub(crate) fn one(&self, players: Players) -> Option<Seat> {
        self.in_turn_order(players).next()
    }

    /// The one player who makes a choice the effect asks of `players`, which no one else
    /// performs: [`Run::one`], or, for a player who has left the game, the player the
    /// controller chooses in their place (`game::leave::chooser`, see CR 800.4g).
    pub(crate) fn chooser(&self, players: Players) -> Option<Seat> {
        let player = self.one(players)?;
        let s = self.state();
        if s.has_departures() && !s.players().contains(player) {
            return Some(crate::game::leave::chooser(s, self.you(), player));
        }
        Some(player)
    }

    /// The permanents among the objects `objects` names
    /// (see [CR 110.1](https://yawgatog.com/resources/magic-rules/#R1101)): "A permanent is a
    /// card or token on the battlefield."
    pub(crate) fn permanents(&self, objects: Objects) -> Permanents<L> {
        self.state().permanents_in(self.scene().objects(objects))
    }

    /// The objects `objects` names that are not in `zone` already.
    pub(crate) fn elsewhere_than(&self, objects: Objects, zone: Zone) -> Bitboard<L::Slot> {
        let s = &*self.game.state;
        (self.scene().objects(objects)).filter(|slot| s.object(slot).zone() != zone)
    }

    /// Notes who controls each of `leaving`, and what is known of the targets among them,
    /// before the effect moves them, for the instructions after (see CR 608.2h): "the effect
    /// uses the object's last known information."
    ///
    /// A controller is read through the layers, which an instruction before may have
    /// changed, so they are brought up to date first, as the move itself would.
    pub(crate) fn remember(&mut self, leaving: Bitboard<L::Slot>) -> Result<(), Full> {
        self.keep_exiled_source(leaving);
        let game = &mut *self.game;
        layers::refresh(game.state, game.table, game.sink)?;
        // The ability is off the stack, so nothing else keeps its source's row (see CR 608.2h).
        if (game.table).can_either(Capability::ReadsSourceStats, Capability::ReadsChosen)
            && let Some(source) = self.resolving.entry.source()
            && leaving.contains(source.slot)
            && let Some(permanent) = game.state.permanent(source)
        {
            game.state.record_last_known(permanent)?;
        }
        // Nor for what granted it, as an Aura its own ability sacrifices.
        if game.table.can(Capability::ReadsGranter)
            && let Some(granter) = self.resolving.entry.paid()
            && leaving.contains(granter.slot)
            && let Some(permanent) = game.state.permanent(granter)
        {
            game.state.record_last_known(permanent)?;
        }
        // Nor for what it triggered on.
        if game.table.can(Capability::ReadsTriggeringController) {
            let entry = &self.resolving.entry;
            crate::stack::trigger::keep_resolving_object(game.state, game.table, entry, leaving)?;
        }
        // Nor for a spell it triggered on that this effect moves off the stack (see CR 608.2h).
        if game.table.can(Capability::ReadsDepartedTriggeringSpell)
            && let Some(object) = self.resolving.entry.info().and_then(|info| info.object)
            && leaving.contains(object.slot)
            && let Some(spell) = game.state.spell(object)
        {
            game.state.record_departed_spell(game.table, spell)?;
        }
        // Nor for what its source is attached to.
        if game.table.can(Capability::ReadsDepartedHost) {
            let entry = &self.resolving.entry;
            crate::stack::trigger::keep_resolving_host(game.state, game.table, entry, leaving)?;
        }
        // Nor for a target that goes on to deal damage once it is gone (see CR 608.2h).
        if kept::deals_from_a_target(self.resolving.ability) {
            for target in self.resolving.entry.targets.as_slice() {
                if let Some(object) = target.as_object()
                    && leaving.contains(object.slot)
                    && let Some(permanent) = game.state.permanent(object)
                {
                    game.state.record_last_known(permanent)?;
                }
            }
        }
        let s = &*self.game.state;
        let taker = self.taker();
        self.registers.controlled = Table::from_fn(|player| {
            leaving.filter(|slot| s.controller_or_owner(slot).unwrap_or(taker).index() == player)
        });
        for (place, target) in placed(self.resolving.entry.targets.as_slice()) {
            let Some(object) = target.as_object().and_then(|object| s.current(object)) else {
                continue;
            };
            let object = object.reference();
            if self.registers.legal.contains(place) && leaving.contains(object.slot) {
                *self.registers.known.at_mut(place.index()) = self.scene().known(object.slot);
                self.registers.noted.insert(place);
                if self.game.table.can(Capability::ReadsSplicedCards) {
                    let cards = crate::casting::splice::kept(s, self.game.table, object.slot)?;
                    (self.registers.spliced).extend(cards.iter().map(|&card| (place, card)));
                }
            }
        }
        Ok(())
    }

    /// Keeps the cards an instruction showed for the rest of the effect.
    pub(crate) fn keep_looked(&mut self, cards: Bitboard<L::Slot>) {
        let s = self.state();
        self.registers.looked = cards.fold(Vec::new(), |mut looked, slot| {
            looked.push(s.object_ref(slot));
            looked
        });
    }

    /// The cards the last instruction to look at any showed, that are still in the library of
    /// `owner`: none once it is shuffled, as each card in it is a new object then (see CR 701.20d),
    /// which the effect can't find (see CR 400.7).
    pub(crate) fn looked_in_library(&self, owner: Seat) -> Bitboard<L::Slot> {
        let (s, looked) = (self.state(), &self.registers.looked);
        let current = looked.iter().filter(|&&card| s.is_current(card));
        let current: Bitboard<L::Slot> = current.map(|card| card.slot).collect();
        current & s.zone(ZoneKey::Of(owner, Zone::Library))
    }

    /// [`State::with_piles`](crate::state::State::with_piles), read before the move.
    #[inline]
    pub(crate) fn with_piles(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        self.game.state.with_piles(objects)
    }

    /// The outcome of an instruction that moved `permanents` off the battlefield: those that
    /// left it, as they are now, which later instructions of the same effect act on
    /// ([CR 400.7j](https://yawgatog.com/resources/magic-rules/#R4007j)): "If an effect
    /// causes an object to move to a public zone, other parts of that effect can find that object."
    pub(crate) fn left_the_battlefield(&self, permanents: Bitboard<L::Slot>) -> Outcome<L> {
        let s = &*self.game.state;
        // A card still under a merged or melded permanent that stayed has not moved.
        Outcome::acted_on(
            s,
            permanents
                .filter(|slot| !matches!(s.object(slot).zone(), Zone::Battlefield | Zone::Merged)),
        )
    }

    /// The outcome of an instruction that moved `objects` to `zone`: those that are there.
    pub(crate) fn now_in(&self, objects: Bitboard<L::Slot>, zone: Zone) -> Outcome<L> {
        let s = &*self.game.state;
        Outcome::acted_on(s, objects.filter(|slot| s.object(slot).zone() == zone))
    }
}

/// What "the number of times this ability has resolved this turn" is of the activated ability
/// `subject` resolving, this resolution counted: what its permanent remembers, or this one
/// alone once that has left.
#[cold]
#[inline(never)]
fn activated_resolutions<L: Layout>(s: &State<L>, subject: &PendingTrigger<L>) -> L::Count {
    match subject.of.source.filter(|&source| s.is_current(source)) {
        Some(source) => s.resolutions(source.slot, subject.of.ability.number()),
        None => L::Count::from(1_u8),
    }
}
