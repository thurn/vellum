//! Carrying out effect data's instructions. [`Run`] holds one resolution's game and what it
//! keeps between instructions, [`Run::carry_out`] carries out one instruction, and
//! [`instructions`] is the table of every instruction's arm.
//!
//! Implements: CR 400.7j

use vellum_card::{Amount, ChosenKind, Effect, Objects, Players};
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
use crate::interpret::scene::{Known, Outcome, Registers, Sacrificed, Scene};
use crate::layout::{Layout, Queue, Table, TargetRow};
use crate::resolution::Resolution;
use crate::state::{
    AbilityRef, PendingTrigger, StackItem, State, TARGETS, TargetPlaces, TriggerInfo,
    TriggeredAbility, Zone, ZoneKey, placed,
};
use crate::table::Capability;

mod choices;
mod dealing;
mod discarded;
mod each_object;
mod exiled;
mod instructions;
mod rolls;
pub(crate) use choices::no_primitive;

/// One resolution of an ability written as data: the game, what is resolving in it, and
/// what it keeps between instructions.
pub struct Run<'c, 'a, L: Layout> {
    game: &'c mut Game<'a, L>,
    resolving: &'c mut Resolution<'a, L>,
    subject: PendingTrigger<L>,
    registers: Registers<L>,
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
            info: entry.info().copied().unwrap_or_else(|| TriggerInfo {
                object: entry.paid(),
                ..TriggerInfo::default()
            }),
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
        Run {
            game,
            resolving,
            subject,
            registers: Registers {
                legal,
                chosen,
                counters_paid,
                ..Registers::default()
            },
        }
    }

    /// The same run with `player` as "that player": the player a replacement of draws runs
    /// its instructions for, who would have drawn.
    pub(crate) fn for_player(mut self, player: Seat) -> Self {
        self.registers.that_player = Some(player);
        self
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

    /// The game and the resolution, for a library function that asks.
    pub(crate) fn resolving(&mut self) -> (&mut Game<'a, L>, &mut Resolution<'a, L>) {
        (&mut *self.game, &mut *self.resolving)
    }

    /// Records that `player` revealed `cards` in this resolution, for the instructions after the
    /// one that revealed them ([`Objects::RevealedBy`](vellum_card::Objects::RevealedBy)).
    pub(crate) fn note_revealed(&mut self, player: Seat, cards: Bitboard<L::Slot>) {
        let revealed =
            (self.registers.revealed).get_or_insert_with(|| Table::filled(Bitboard::EMPTY));
        revealed[player.index()] |= cards;
    }

    /// Keeps `value` as what this resolution chose, for the instructions after the one that
    /// chose it ([`vellum_card::Condition::HasChosenName`]).
    pub(crate) fn remember_chosen(&mut self, value: ChosenValue<L>) {
        self.registers.chosen = Some(value);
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

    /// The state as it is now, to read.
    pub(crate) fn state(&self) -> &State<L> {
        self.game.state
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

    /// [`Run::remember`] keeps a row of a source that an instruction is about to move. One that
    /// stayed, being indestructible or regenerated, has no last-known information: "the effect
    /// uses the current information of that object if it's in the public zone it was expected
    /// to be in" (see CR 608.2h).
    fn forget_source_that_stayed(&mut self) {
        let s = &mut *self.game.state;
        if let Some(source) = self.resolving.entry.source()
            && let Some(permanent) = s.permanent(source)
        {
            s.forget_current_sources(core::iter::once(permanent.slot()).collect());
        }
    }

    /// Has the event in progress go on through what each player does of `effect`, if it is one
    /// action they take at the same time (see CR 101.4) and the game has an ability that asks.
    /// Returns what [`Run::release_event`] takes.
    fn hold_event(&mut self, effect: &'static Effect) -> Option<bool> {
        let heard = self.game.table.listens_anywhere();
        (heard.intersects(FiredTogether::<L>::KINDS)
            && (matches!(effect, Effect::Tap(_)) || instructions::at_once(effect)))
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

    /// Notes that the instruction being carried out dealt damage to a player, where `dealt`,
    /// for the rest of the resolution ([`vellum_card::Condition::DealtDamageToPlayer`]).
    pub(crate) fn dealt_to_player(&mut self, dealt: bool) {
        self.registers.player_damaged |= dealt;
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
        payment::give_up(self, chosen | suffered)?;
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

    /// "Each player may [effect]", where the effect is several instructions: every player says in
    /// turn order whether they will, against the same game, and then it is done for those who said
    /// so (see [CR 101.4]): "First, the active player ... makes any choices required, then the next
    /// player in turn order ... makes any choices required, followed by the remaining nonactive
    /// players in turn order. Then the actions happen simultaneously." So nobody who has yet to
    /// answer sees the cards that an earlier player exiled.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    #[cold]
    #[inline(never)]
    fn for_each_player_may(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    ) -> Flow {
        let first = self.first_of(starting_with_you);
        let who = self.scene().players(players);
        let mut agreed = crate::PlayerSet::NOBODY;
        for player in self.state().players_in_turn_order_from(first, who) {
            if may::agrees(self, player)? {
                agreed.insert(player);
            }
        }
        let held = self.hold_event(effect);
        let done = self.each_of(first, agreed, effect);
        self.release_event(held);
        done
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
        let who = self.scene().players(players);
        self.each_of(self.first_of(starting_with_you), who, effect)
    }

    /// Carries out `effect` for each player of `who` in turn order from `first`.
    #[inline]
    fn each_of(&mut self, first: Seat, who: crate::PlayerSet, effect: &'static Effect) -> Flow {
        let (before, outer) = (self.registers.outcome, self.registers.that_player);
        let mut together = Outcome::NOTHING;
        let mut controlled = self.registers.controlled.clone();
        for player in self.state().players_in_turn_order_from(first, who) {
            self.registers.that_player = Some(player);
            self.registers.outcome = before;
            self.carry_out(effect)?;
            together = together.with(self.registers.outcome)?;
            let theirs = &self.registers.controlled;
            controlled = Table::from_fn(|player| controlled[player] | theirs[player]);
        }
        self.registers.that_player = outer;
        self.registers.outcome = together;
        self.registers.controlled = controlled;
        Ok(())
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
        let game = &mut *self.game;
        layers::refresh(game.state, game.table, game.sink)?;
        // The resolving ability is off the stack, so nothing else keeps a row for its source,
        // whose power and toughness a later instruction may still read (see CR 608.2h).
        if game.table.can(Capability::ReadsSourceStats)
            && let Some(source) = self.resolving.entry.source()
            && leaving.contains(source.slot)
            && let Some(permanent) = game.state.permanent(source)
        {
            game.state.record_last_known(permanent)?;
        }
        // Nor for what granted it, as an Aura its own ability sacrifices, whose controller a
        // later instruction still names.
        if game.table.can(Capability::ReadsGranter)
            && let Some(granter) = self.resolving.entry.paid()
            && leaving.contains(granter.slot)
            && let Some(permanent) = game.state.permanent(granter)
        {
            game.state.record_last_known(permanent)?;
        }
        // Nor for what its source is attached to.
        if game.table.can(Capability::ReadsDepartedHost) {
            let entry = &self.resolving.entry;
            crate::stack::trigger::keep_resolving_host(game.state, game.table, entry, leaving)?;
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

    /// Keeps what an instruction sacrificed for the rest of the effect.
    pub(crate) fn keep_sacrificed(&mut self, sacrificed: Sacrificed<L>) {
        self.registers.sacrificed = Some(Box::new(sacrificed));
    }

    /// Keeps the permanents whose abilities an instruction countered
    /// ([`Objects::CounteredSources`]).
    pub(crate) fn keep_countered_sources(&mut self, sources: Bitboard<L::Slot>) {
        self.registers.countered_sources = sources;
    }

    /// Keeps the players who did not pay what an instruction offered each of them, for the rest of
    /// the effect ([`Players::Unpaid`]).
    pub(crate) fn keep_unpaid(&mut self, unpaid: PlayerSet) {
        self.registers.unpaid = unpaid;
    }

    /// Keeps the players an instruction to sacrifice or to discard found nothing for, for the
    /// rest of the effect ([`Players::Unable`]).
    pub(crate) fn keep_unable(&mut self, unable: PlayerSet) {
        self.registers.unable = unable;
    }

    /// Adds `tapped`, which an instruction to tap has just tapped, to what the effect has
    /// tapped ([`Objects::Tapped`]).
    pub(crate) fn keep_tapped(&mut self, tapped: L::Slot) {
        let tapped = self.game.state.object_ref(tapped);
        self.registers.tapped.push(tapped);
    }

    /// Keeps `milled`, where they are now, as what the last instruction to mill milled
    /// ([`Objects::Milled`]).
    pub(crate) fn keep_milled(&mut self, milled: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.milled = milled.fold(Vec::new(), |mut kept, slot| {
            kept.push(s.object_ref(slot));
            kept
        });
    }

    /// Keeps how many counters a payment of any number of them paid, for the rest of the effect
    /// ([`vellum_card::Amount::CountersPaid`]).
    pub(crate) fn keep_counters_paid(&mut self, paid: L::Count) {
        self.registers.counters_paid = paid;
    }

    /// Keeps how many cards a surveil left on top of a library, for the rest of the effect
    /// ([`vellum_card::Amount::KeptOnTop`]).
    pub(crate) fn keep_kept_on_top(&mut self, kept: L::Count) {
        self.registers.kept_on_top = kept;
    }

    /// Keeps the cards among `destroyed` that reached a graveyard for the rest of the effect
    /// ([`Objects::DestroyedBySpell`]). A token there is no card (see CR 111.6).
    pub(crate) fn keep_destroyed(&mut self, destroyed: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.destroyed |= destroyed.filter(|slot| {
            let object = s.object(slot);
            object.zone() == Zone::Graveyard && !object.is_token()
        });
    }

    /// `objects` with the other cards of each merged or melded permanent among them: what an
    /// instruction that moves them finds once they have moved (see [CR 713.8c]): "If an effect
    /// can find the new object that a melded permanent becomes as it leaves the battlefield, it
    /// finds both cards." The same holds of a merged permanent (see [CR 731.3c]): "it finds all
    /// of those objects." Read before the move. One AND while no permanent is made of several
    /// cards.
    ///
    /// [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    #[inline]
    pub(crate) fn with_piles(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        if self.game.state.has_piles() {
            self.with_piles_now(objects)
        } else {
            objects
        }
    }

    /// The rare path of [`Run::with_piles`], out of line.
    #[cold]
    #[inline(never)]
    fn with_piles_now(&self, objects: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        let s = &*self.game.state;
        objects.fold(objects, |found, slot| {
            if s.object(slot).on_battlefield() {
                s.pile(slot)
                    .fold(found, |found, card| found | Bitboard::single(card))
            } else {
                found
            }
        })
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
