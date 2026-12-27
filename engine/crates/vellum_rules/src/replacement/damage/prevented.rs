//! Damage prevented by an ability with an additional effect that counts it: one of the permanent
//! it would be dealt to, which puts that many counters on the permanent
//! ([`Replaced::DamageToThis`], or only noncombat damage, [`Replaced::NoncombatDamageToThis`]),
//! one that puts a single counter on its own permanent for each
//! source ([`Rewrite::PreventAndPutCounter`]), one of any permanent, which has players mill that many cards
//! ([`Rewrite::PreventAndMill`]) or a multiple of it ([`Rewrite::PreventAndMillTimes`]), or one of the permanent that would deal it, which has two
//! players draw half that many ([`Rewrite::PreventAndBothDrawHalf`]). An ability of the permanent
//! dealt it may instead trigger for that amount ([`Rewrite::PreventAndTrigger`]), or remove up to
//! that many counters from itself and trigger for the number removed
//! ([`Rewrite::PreventAndRemoveCounters`]), and a shield may carry out an effect that reads the
//! amount ([`ShieldFilter::Then`]). The counters that an ability puts instead of damage, which it
//! does not prevent ([`Rewrite::AsCounters`]), are kept and put with these.
//!
//! [`ShieldFilter::Then`]: crate::state::ShieldFilter::Then
//!
//! Implements: CR 615.5
//!
//! [CR 615.5](https://yawgatog.com/resources/magic-rules/#R6155): "Some prevention effects also
//! include an additional effect, which may refer to the amount of damage that was prevented.
//! The prevention takes place at the time the original event would have happened; the rest of
//! the effect takes place immediately afterward."

use vellum_card::{AbilityIx, Amount, Behavior, Effect, FaceIx, Players};
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Candidate, Change, Key};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, ObjectAbility, Replaced, Replacement, Rewrite};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Recipient, ReplacementKind};
use crate::resolution::Resolution;
use crate::state::{
    AbilityRef, CounterKind, ObjectRef, PendingTrigger, ShieldRider, State, TriggerInfo,
    TriggeredAbility,
};
use crate::table::GameTable;
use crate::zones::counters;

/// The most permanents and abilities that damage dealt at one time is kept for in `Small`; one
/// more makes the game continue in `Large`.
const MOST: usize = 8;

/// The counters one ability of a permanent will put on it, or remove from it, for the damage it
/// applied to so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Row<L: Layout> {
    on: ObjectRef<L>,
    ability: ObjectAbility,
    /// The player who puts counters instead of the damage ([`Rewrite::AsCounters`]), whose
    /// permanent has the ability. None where the ability is one of the permanent `on`.
    instead: Option<Seat>,
    kind: CounterKind,
    change: CounterChange<L>,
    amount: L::Count,
}

/// How many counters the damage that an ability prevents removes from its permanent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Removal {
    /// One for the whole event ([`Rewrite::PreventAndRemoveOneCounter`],
    /// [`Rewrite::PreventAlwaysAndRemoveOneCounter`]).
    One,
    /// One for each damage. The reflexive ability at this place of the same face, if there is one,
    /// triggers for the number removed ([`Rewrite::PreventAndRemoveCounters`]).
    ThatMany(Option<AbilityIx>),
}

/// Each ability removes one counter or counts damage across simultaneous sources (see CR 510.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum CounterChange<L: Layout> {
    Add,
    RemoveOne,
    /// Removes a counter for each damage. The reflexive ability, if any, triggers this many times
    /// for the number of counters removed.
    RemoveThatMany(Option<(On<L>, u64)>),
}

/// An ability of a card's face, which outlasts the permanent it was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct On<L: Layout> {
    card: L::Card,
    face: FaceIx,
    ability: AbilityIx,
}

/// What follows for the damage an ability or a shield prevented.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Then<L: Layout> {
    /// These players each mill that many.
    Mill(PlayerSet),
    /// The permanent's controller and this player each draw that many, which is half the damage.
    BothDraw(Seat),
    /// This reflexive ability triggers and carries that much, as "When damage is prevented
    /// this way, [effect]" says (see CR 603.12).
    ///
    /// It triggers this many times: once, or for damage other than combat damage once for each
    /// token of the stack dealt it, as each is dealt the amount and has the ability.
    Trigger(On<L>, u64),
    /// The body of this ability is carried out, and reads that much as the amount it carries:
    /// "If damage is prevented this way, [effect]". It never uses the stack.
    CarryOut(On<L>),
    /// The shield's timestamp, its rider and the target chosen when the spell was cast.
    Offer(u16, On<L>, ObjectRef<L>),
    /// The spell deals that much to its second target, asking nothing: the shield's timestamp, its
    /// rider and that target ([`ShieldFilter::DealsTo`]). Or, with no rider, to the controller of the
    /// source of the damage ([`ShieldFilter::DealsBack`]).
    ///
    /// [`ShieldFilter::DealsTo`]: crate::state::ShieldFilter::DealsTo
    /// [`ShieldFilter::DealsBack`]: crate::state::ShieldFilter::DealsBack
    Deal(u16, Option<On<L>>, Recipient<L>),
}

/// What follows for the damage one ability or shield prevented so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Cards<L: Layout> {
    /// The permanent with the ability, which may leave before the cards are milled or drawn. None
    /// for the shield of an ability with no source.
    by: Option<ObjectRef<L>>,
    /// Its controller, or the player who made the shield.
    you: Seat,
    /// The ability, or none for a shield.
    ability: Option<ObjectAbility>,
    then: Then<L>,
    amount: L::Count,
}

/// The counters to put, and the cards to mill or draw, for damage dealt at one time. The damage of several sources is one
/// event (see CR 510.2), so each ability puts one total once all of it has been dealt or
/// prevented ([`Prevented::put`]), and a replacement of counters applies to that total once.
pub(crate) struct Prevented<L: Layout> {
    rows: L::Queue<Option<Row<L>>, MOST>,
    cards: L::Queue<Option<Cards<L>>, MOST>,
    /// The permanents whose shield counters' prevention effect removed a counter for this damage
    /// ([`super::Damage::shielded`]), which a redirection may send more of it to.
    shielded: Bitboard<L::Slot>,
    /// The tokens of the stack that is dealing the damage now, each of which would deal the
    /// amount being replaced, or 1.
    tokens: u64,
    /// The tokens of that stack that deal the amount being replaced together, or 1.
    together: u64,
}

impl<L: Layout> Prevented<L> {
    pub(crate) fn new() -> Self {
        Self {
            rows: Default::default(),
            cards: Default::default(),
            shielded: Bitboard::EMPTY,
            tokens: 1,
            together: 1,
        }
    }

    /// An empty list where a permanent now replaces damage or a shield is on something, or none,
    /// so that a game without either keeps nothing.
    #[inline]
    pub(crate) fn while_replacing(s: &State<L>) -> Option<Self> {
        (s.replacing()
            .is_some_and(|r| r.replaces(ReplacementKind::Damage))
            || s.has_prevention_shields())
        .then(Self::new)
    }

    /// Counts the damage prevented from now on once for each of `tokens`, which one replacement of
    /// the damage of a stack of tokens stands for.
    pub(crate) fn of_tokens(&mut self, tokens: u64) {
        (self.tokens, self.together) = (tokens, 1);
    }

    /// Counts the damage prevented from now on as dealt by `tokens` tokens of a stack together.
    pub(crate) fn of_stack(&mut self, tokens: u64) {
        (self.tokens, self.together) = (1, tokens);
    }

    /// How many sources deal the amount being replaced together: the tokens of a stack
    /// ([`Prevented::of_stack`]), or 1.
    pub(super) fn sources(&self) -> u64 {
        self.together
    }

    /// Notes that the shield counters of `on` prevented some of the damage.
    pub(super) fn shield(&mut self, on: ObjectRef<L>) {
        self.shielded.insert(on.slot);
    }

    /// Whether the shield counters of `to` already prevented some of the damage.
    pub(crate) fn shielded(&self, to: Recipient<L>) -> bool {
        matches!(to, Recipient::Permanent(r) if self.shielded.contains(r.slot))
    }

    /// Adds `amount` damage that `ability` of the permanent `on` applied to. Damage that can't
    /// be prevented counts too (see CR 615.12).
    pub(super) fn add(
        &mut self,
        on: ObjectRef<L>,
        ability: ObjectAbility,
        kind: CounterKind,
        amount: L::Count,
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability,
            instead: None,
            kind,
            change: CounterChange::Add,
            amount,
        })
    }

    /// Adds `amount` counters of `kind` to put on the permanent `on` instead of as much damage
    /// from each token of the stack that would deal it, by the `ability` of a permanent that `by`
    /// controls. They are put with the counters of the other damage dealt at the same time.
    pub(super) fn instead(
        &mut self,
        on: ObjectRef<L>,
        (by, ability): (Seat, ObjectAbility),
        kind: CounterKind,
        amount: L::Count,
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability,
            instead: Some(by),
            kind,
            change: CounterChange::Add,
            amount: crate::combat::stacks::scale_damage::<L>(amount, self.tokens),
        })
    }

    /// Adds one counter of `kind`, which `ability` of the permanent `by` puts on it for the source
    /// of the damage it applied to, however much that was: one for each token of a stack, as each
    /// is a source. Damage that can't be prevented counts too (see CR 615.12).
    pub(super) fn one(
        &mut self,
        by: ObjectRef<L>,
        ability: ObjectAbility,
        kind: CounterKind,
    ) -> Result<(), Full> {
        let sources = self.tokens.checked_mul(self.together);
        let sources = sources.and_then(L::Count::try_from_u64);
        self.add(by, ability, kind, sources.ok_or_else(Full::here)?)
    }

    /// The counters stay until [`Prevented::put`], so every simultaneous source finds them.
    /// Damage that can't be prevented counts too (see CR 615.12).
    pub(super) fn remove(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        (kind, removal): (CounterKind, Removal),
        (amount, combat): (L::Count, bool),
    ) -> Result<(), Full> {
        let change = match removal {
            Removal::ThatMany(then) => CounterChange::RemoveThatMany(
                then.map(|then| reflexive(game, (by, ability), then, combat)),
            ),
            Removal::One => CounterChange::RemoveOne,
        };
        self.row(Row {
            on: game.state().object_ref(by),
            ability,
            instead: None,
            kind,
            change,
            amount,
        })
    }

    /// Adds `new` to the row of its permanent and ability.
    fn row(&mut self, new: Row<L>) -> Result<(), Full> {
        let mut rows = self.rows.as_mut_slice().iter_mut().flatten();
        let key = |row: &Row<L>| (row.on, row.ability, row.instead, row.kind);
        if let Some(row) = rows.find(|row| key(row) == key(&new)) {
            if !matches!(row.change, CounterChange::RemoveOne) {
                row.amount = row.amount.checked_add(new.amount).ok_or_else(Full::here)?;
            }
            return Ok(());
        }
        self.rows.push(Some(new))
    }

    /// Adds `amount` damage that `ability` of the permanent `by.0`, which `by.1` controls, applied
    /// to, for `players` to mill `times` that many cards. Damage that can't be prevented counts too (see
    /// CR 615.12).
    pub(super) fn mill(
        &mut self,
        (by, you): (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        (players, times): (PlayerSet, u8),
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = amount.checked_mul(times.into()).ok_or_else(Full::here)?;
        self.then((by, you), ability, Then::Mill(players), amount)
    }

    /// Adds `amount` damage that the permanent `by.0`, which `by.1` controls, would deal to
    /// `player` and that its `ability` applied to, for that player and the controller to each draw
    /// half that many cards, rounded down: one damage draws nothing. Each token of a stack deals
    /// its damage and halves it by an ability of its own. Damage that can't be prevented counts too
    /// (see CR 615.12).
    pub(super) fn draw_half(
        &mut self,
        by: (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        player: Seat,
        amount: L::Count,
    ) -> Result<(), Full> {
        let each = amount.to_u64() / self.together;
        let half = L::Count::try_from_u64(each / 2 * self.together).ok_or_else(Full::here)?;
        if half.is_zero() {
            return Ok(());
        }
        self.then(by, ability, Then::BothDraw(player), half)
    }

    /// Adds `amount` damage that `ability` of the permanent `by` prevented, for the reflexive
    /// ability at `then` of the same face to trigger once for all of it.
    pub(super) fn trigger(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        then: AbilityIx,
        (amount, combat): (L::Count, bool),
    ) -> Result<(), Full> {
        let (on, times) = reflexive(game, (by, ability), then, combat);
        let s = game.state();
        let by = (s.object_ref(by), s.controller(by));
        self.then(by, ability, Then::Trigger(on, times), amount)
    }

    /// All the damage prevented by one shield at one time counts once (see CR 120.4,
    /// CR 615.5). A second shield from the same card has its own timestamp.
    pub(super) fn prevented_by(
        &mut self,
        s: &State<L>,
        shield: crate::state::ShieldAt<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        use crate::state::ShieldFilter;
        let on = |face, ability| On {
            card: shield.source,
            face,
            ability,
        };
        let (spell, then) = match shield.shield.filter {
            ShieldFilter::Then(rider) => {
                return self.shield_rider((shield.source, rider), amount);
            }
            ShieldFilter::Linked(link) => {
                let on = on(link.face, link.ability);
                (
                    link.spell(),
                    Then::Offer(shield.timestamp, on, link.target()),
                )
            }
            ShieldFilter::DealsTo(link) => {
                let (on, to) = (on(link.face, link.ability), link.target());
                let to = Recipient::Permanent(to);
                (link.spell(), Then::Deal(shield.timestamp, Some(on), to))
            }
            ShieldFilter::DealsToPlayer(rider) => {
                let on = on(rider.face, rider.ability);
                let to = Recipient::Player(rider.player);
                (rider.spell, Then::Deal(shield.timestamp, Some(on), to))
            }
            ShieldFilter::DealsBack(rider) => {
                // Who controls the source now, as it would deal its damage.
                let Some(player) = super::source_controller(s, rider.source) else {
                    return Ok(());
                };
                let to = Recipient::Player(player);
                (rider.spell, Then::Deal(shield.timestamp, None, to))
            }
            ShieldFilter::Any
            | ShieldFilter::Source(_)
            | ShieldFilter::FromObject(_)
            | ShieldFilter::Permanents(_)
            | ShieldFilter::Sources(_)
            | ShieldFilter::OfColor(_) => return Ok(()),
        };
        let amount = crate::combat::stacks::scale_damage::<L>(amount, self.tokens);
        if let Some(row) = self
            .cards
            .as_mut_slice()
            .iter_mut()
            .flatten()
            .find(|row| row.then == then)
        {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.cards.push(Some(Cards {
            by: Some(spell),
            // The player it is on made a linked shield. A shield on a creature asks nobody
            // anything, and what the game keeps of its spell says who controls the damage.
            you: (shield.player).unwrap_or_else(|| s.turn().active()),
            ability: None,
            then,
            amount,
        }))
    }

    /// Adds `amount` damage that a shield made by the card `rider.0` prevented, for the player who
    /// made it to carry out its additional effect (see CR 615.5). Each shield is used up by the
    /// damage it prevents, so each has a row of its own.
    pub(super) fn shield_rider(
        &mut self,
        (card, rider): (L::Card, ShieldRider<L>),
        amount: L::Count,
    ) -> Result<(), Full> {
        let on = On {
            card,
            face: rider.face,
            ability: rider.ability,
        };
        self.cards.push(Some(Cards {
            by: rider.by,
            you: rider.you,
            ability: None,
            then: Then::CarryOut(on),
            amount,
        }))
    }

    /// Adds `amount` cards, for each token of the stack that deals the damage, to those that
    /// `ability` of the permanent `by.0`, which `by.1` controls, has players mill or draw.
    fn then(
        &mut self,
        (by, you): (ObjectRef<L>, Seat),
        ability: ObjectAbility,
        then: Then<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = crate::combat::stacks::scale_damage::<L>(amount, self.tokens);
        let mut cards = self.cards.as_mut_slice().iter_mut().flatten();
        if let Some(row) =
            cards.find(|c| (c.by, c.ability, c.then) == (Some(by), Some(ability), then))
        {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.cards.push(Some(Cards {
            by: Some(by),
            you,
            ability: Some(ability),
            then,
            amount,
        }))
    }

    /// What each shield has `player` gain once the damage has been dealt: "You gain life equal to
    /// the damage prevented this way." That life is gained in the same damage event, as in the
    /// second example under another rule (see [CR 120.4d]): "5 damage is dealt to the defending
    /// player, the defending player gains 5 life".
    ///
    /// [CR 120.4d]: https://yawgatog.com/resources/magic-rules/#R1204d
    #[allow(
        clippy::disallowed_methods,
        reason = "the ability is one printed on the face whose ability made the shield"
    )]
    pub(crate) fn life_to_gain(
        &self,
        t: &GameTable,
        player: Seat,
    ) -> impl Iterator<Item = L::Count> {
        (self.cards.iter().flatten()).filter_map(move |row| {
            let Then::CarryOut(on) = row.then else {
                return None;
            };
            let ability = &t.def(on.card).face(on.face).abilities[on.ability.index()];
            let gains = matches!(
                ability.body(),
                Behavior::Data(Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Carried,
                })
            );
            (gains && row.you == player).then_some(row.amount)
        })
    }

    /// Puts each ability's counters on its permanent or removes them from it, if it is still on
    /// the battlefield, and has the players of each ability that mills or draws cards do so, in
    /// turn order (see CR 101.4).
    /// A player who is both of the two who draw draws twice.
    #[cold]
    #[inline(never)]
    pub(crate) fn put(self, game: &mut Game<'_, L>) -> Result<(), Full> {
        for row in self.rows.iter().flatten() {
            let Some(permanent) = game.state.permanent(row.on) else {
                continue;
            };
            // The permanent's own ability puts them, so its controller does (see CR 109.5).
            // Counters put instead of damage are put by the controller of the ability that says so.
            let you = (row.instead).unwrap_or_else(|| game.state.controller(permanent.slot()));
            let trigger = match row.change {
                CounterChange::Add => {
                    let by = counters::Putter::effect(you);
                    counters::add(game, permanent, row.kind, row.amount, by)?;
                    continue;
                }
                CounterChange::RemoveOne => {
                    if !game.state.counters_of(permanent.slot(), row.kind).is_zero() {
                        counters::remove(game, permanent, row.kind, L::Count::ONE)?;
                    }
                    continue;
                }
                CounterChange::RemoveThatMany(trigger) => trigger,
            };
            // All the damage is prevented however few counters there are, and the ability
            // counts only those removed. It triggers when one or more are (see CR 603.12).
            let held = game.state.counters_of(permanent.slot(), row.kind);
            let removed = row.amount.min(held);
            if removed.is_zero() {
                continue;
            }
            counters::remove(game, permanent, row.kind, removed)?;
            let Some((on, times)) = trigger else {
                continue;
            };
            let cards = Cards {
                by: Some(row.on),
                you,
                ability: Some(row.ability),
                then: Then::Trigger(on, times),
                amount: removed,
            };
            trigger_for(game, &cards, on, times)?;
        }
        for cards in self.cards.iter().flatten() {
            if let Then::Trigger(on, times) = cards.then {
                trigger_for(game, cards, on, times)?;
                continue;
            }
            if let Then::Offer(_, on, target) = cards.then {
                offer_damage(game, cards, on, target)?;
                continue;
            }
            if let Then::Deal(_, on, to) = cards.then {
                deal_prevented(game, cards, on, to)?;
                continue;
            }
            if let Then::CarryOut(on) = cards.then {
                carry_out(game, cards, on)?;
                continue;
            }
            for player in game.state.players_in_turn_order(game.state.players()) {
                let times = match cards.then {
                    Then::Mill(players) => u8::from(players.contains(player)),
                    Then::BothDraw(that) => {
                        u8::from(player == cards.you) + u8::from(player == that)
                    }
                    Then::Trigger(..) | Then::CarryOut(_) | Then::Offer(..) | Then::Deal(..) => 0,
                };
                for _ in 0..times {
                    if let Some(by) = cards.by {
                        game.sink.enter_source(|| by);
                    }
                    let done = if let Then::Mill(_) = cards.then {
                        crate::actions::mill::mill(game, player, cards.amount).map(|_| ())
                    } else {
                        crate::zones::drawing::draw(game, player, cards.amount)
                    };
                    if cards.by.is_some() {
                        game.sink.leave();
                    }
                    done?;
                }
            }
        }
        Ok(())
    }
}

/// The spell deals new damage immediately after the prevention (CR 615.5), and is itself the
/// source of that damage (see CR 120.7). The target was checked on resolution (see CR 608.2b).
/// A zone change makes it a new object (see CR 400.7), even if the same card is back.
#[allow(
    clippy::disallowed_methods,
    reason = "the shield identifies its printed rider"
)]
fn offer_damage<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: On<L>,
    target: ObjectRef<L>,
) -> Result<(), Full> {
    use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
    use vellum_card::{Prompt, Purpose};
    let Some(spell) = row.by else { return Ok(()) };
    if row.amount.is_zero() || !can_be_dealt(game.state, target) {
        return Ok(());
    }
    crate::coverage::hit(&game.table.def(on.card).face(on.face).abilities[on.ability.index()]);
    let mut options = L::Queue::<Opt<L>, OPTIONS>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let count = u16::try_from(row.amount.to_u64()).unwrap_or(u16::MAX);
    let choice = Decision::options(
        row.you,
        DecisionKind::YesNo,
        options,
        Prompt::new(Purpose::MayDamage).count(count),
    )
    .about(Bitboard::single(target.slot));
    let answer = crate::replacement::answer(game.state, game.sink, &choice)?;
    if choice.candidates.option(answer) == Some(Opt::Yes) {
        spell_deals(game, spell, Recipient::Permanent(target), row.amount)?;
    }
    Ok(())
}

/// Whether damage can be dealt to `target`: it is on the battlefield as the object it was, and a
/// creature, a planeswalker or a battle now (see CR 120.1).
fn can_be_dealt<L: Layout>(s: &State<L>, target: ObjectRef<L>) -> bool {
    use vellum_card::Types;
    let dealt = Types::CREATURE.union(Types::PLANESWALKER);
    s.permanent(target).is_some()
        && s.derived(target.slot)
            .types
            .intersects(dealt.union(Types::BATTLE))
}

/// Has `spell` deal its damage after the original event (CR 615.5). Even when several sources
/// dealt that damage, this hit triggers on its own.
fn spell_deals<L: Layout>(
    game: &mut Game<'_, L>,
    spell: ObjectRef<L>,
    to: Recipient<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let together = game.state.deals_at_once();
    game.state.set_dealing_at_once(false);
    game.sink.enter_source(|| spell);
    // Another shield may prevent part of this, and what it does comes after the rest is dealt.
    let mut prevented = Prevented::while_replacing(game.state);
    let kept = prevented.as_mut();
    let result = crate::combat::damage::dealt(game, spell, to, amount, false, false, kept);
    game.sink.leave();
    game.state.set_dealing_at_once(together);
    result?;
    prevented.map_or(Ok(()), |prevented| prevented.put(game))
}

/// "If damage is prevented this way, [this] deals that much damage to any target", or "to that source's
/// controller": the spell deals it to its second target or that player with no choice for anyone (see CR 615.5). The target was checked as the
/// spell resolved, so protection from being targeted gained since changes nothing. A permanent that
/// has left, or a player who has left the game, is dealt none.
#[allow(
    clippy::disallowed_methods,
    reason = "the shield identifies its printed rider"
)]
fn deal_prevented<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: Option<On<L>>,
    to: Recipient<L>,
) -> Result<(), Full> {
    let dealt = match to {
        Recipient::Permanent(target) => can_be_dealt(game.state, target),
        Recipient::Player(player) => game.state.players().contains(player),
    };
    let Some(spell) = row.by.filter(|_| dealt) else {
        return Ok(());
    };
    if let Some(on) = on {
        crate::coverage::hit(&game.table.def(on.card).face(on.face).abilities[on.ability.index()]);
    }
    spell_deals(game, spell, to, row.amount)
}

/// The reflexive ability at `then` of the face whose `ability` the permanent in `by` applied to
/// damage, and how many times it triggers: once for combat damage, which one token of a stack of
/// blockers is dealt, and otherwise once for each token of the stack, as each is dealt it.
fn reflexive<L: Layout>(
    game: &Game<'_, L>,
    (by, ability): (L::Slot, ObjectAbility),
    then: AbilityIx,
    combat: bool,
) -> (On<L>, u64) {
    let s = game.state();
    let (card, face, _) = crate::replacement::ability_card(s, game.table(), by, ability);
    let on = On {
        card,
        face,
        ability: then,
    };
    (on, if combat { 1 } else { s.multiplicity(by) })
}

/// The ability `on` with the amount of `row` for it to read, controlled by the player whose
/// ability or shield prevented the damage.
fn waiting<L: Layout>(row: &Cards<L>, on: On<L>) -> PendingTrigger<L> {
    PendingTrigger {
        of: AbilityRef {
            source: row.by,
            card: on.card,
            face: on.face,
            ability: TriggeredAbility::own(on.ability),
            controller: row.you.into(),
        },
        info: TriggerInfo {
            amount: row.amount,
            ..TriggerInfo::default()
        },
        words: None,
        batch: Default::default(),
    }
}

/// "When damage is prevented this way, [effect]": the reflexive ability `on` triggers for all the
/// damage of `row`, `times` times. It waits with the other triggers, and chooses its targets as it is put
/// on the stack.
fn trigger_for<L: Layout>(
    game: &mut Game<'_, L>,
    row: &Cards<L>,
    on: On<L>,
    times: u64,
) -> Result<(), Full> {
    let Some(batch) = L::Batch::of(times, times > 1) else {
        return Ok(());
    };
    let trigger = PendingTrigger {
        batch,
        ..waiting(row, on)
    };
    crate::stack::trigger::enqueue_reflexive(game.state, game.table, trigger)
}

/// "If damage is prevented this way, [effect]": carries out the body of the ability `on` as a
/// resolution carries out instructions, though nothing is on the stack. The card table refuses a
/// body that asks something (`vellum_card`'s check of [`vellum_card::Replacement::IF_PREVENTED`]).
#[allow(
    clippy::disallowed_methods,
    reason = "the ability is one printed on the face whose ability made the shield"
)]
fn carry_out<L: Layout>(game: &mut Game<'_, L>, row: &Cards<L>, on: On<L>) -> Result<(), Full> {
    let ability = &game.table.def(on.card).face(on.face).abilities[on.ability.index()];
    crate::coverage::hit(ability);
    let mut resolution = Resolution::of_trigger(&waiting(row, on), ability);
    if let Some(by) = row.by {
        game.sink.enter_source(|| by);
    }
    let flow = interpret::resolve_own(game, &mut resolution);
    if row.by.is_some() {
        game.sink.leave();
    }
    interpret::finish(game, flow).map(|_| ())
}

/// Whether an ability of the permanent `to` counts the damage it would be dealt, combat damage
/// or not as `combat` says, to put counters on it, to remove them or to trigger for that much.
/// One test in a game where no permanent replaces damage.
#[inline]
pub(crate) fn puts_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    to: Recipient<L>,
    combat: bool,
    preventable: bool,
) -> bool {
    s.replacing()
        .is_some_and(|r| r.replaces(ReplacementKind::Damage))
        && matches!(to, Recipient::Permanent(r)
            if s.is_current(r) && of(s, t, r, combat, preventable).next().is_some())
}

/// The abilities of the permanent `to` that prevent damage to it, combat damage or not as
/// `combat` says, and put counters on it, remove them or trigger: each with its rewrite.
fn of<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    to: ObjectRef<L>,
    combat: bool,
    preventable: bool,
) -> impl Iterator<Item = (ObjectAbility, &'static Ability, Rewrite)> + 'a {
    let puts = move |slot, a: &Ability, r: &Replacement| match *r {
        Replacement {
            replaces: replaces @ (Replaced::DamageToThis | Replaced::NoncombatDamageToThis),
            rewrite:
                rewrite @ (Rewrite::PreventAndAddCounters(_)
                | Rewrite::PreventAndPutCounter(_)
                | Rewrite::PreventAndRemoveOneCounter(_)
                | Rewrite::PreventAlwaysAndRemoveOneCounter(_)
                | Rewrite::PreventAndRemoveCounters(..)
                | Rewrite::PreventAndTrigger(_)),
        } if slot == to.slot
            && a.kind() == AbilityKind::Replacement
            && (replaces == Replaced::DamageToThis || (!combat && preventable)) =>
        {
            // "While it has a +1/+1 counter on it": the counters come off once all the damage
            // dealt at the same time has been prevented, so every source finds them.
            let applies = if let Rewrite::PreventAndRemoveCounters(kind, _)
            | Rewrite::PreventAndRemoveOneCounter(kind) = rewrite
            {
                !s.counters_of(slot, kind).is_zero()
            } else {
                true
            };
            applies.then_some(rewrite)
        }
        _ => None,
    };
    super::super::replacements(s, t, ReplacementKind::Damage, puts)
        .map(|(_, ability, a, rewrite)| (ability, a, rewrite))
}

/// Adds the abilities of the permanent `to` that prevent damage to it, and put counters on it,
/// remove them or trigger. With `prevents` unset the damage can't be prevented: the counters are
/// put or removed all the same (see CR 615.12), but nothing triggers "when damage is prevented
/// this way". An ability that counts only the damage "prevented this way", of noncombat damage
/// ([`Replaced::NoncombatDamageToThis`]), counts none of that and so isn't offered.
#[cold]
#[inline(never)]
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    to: ObjectRef<L>,
    prevents: bool,
    combat: bool,
    add: &mut impl FnMut(Candidate<L::Slot>) -> Result<(), Full>,
) -> Result<(), Full> {
    for (ability, a, rewrite) in of(s, t, to, combat, prevents) {
        let change = if let Rewrite::PreventAndAddCounters(kind) = rewrite {
            Change::PreventForCounters { kind, prevents }
        } else if let Rewrite::PreventAndPutCounter(kind) = rewrite {
            Change::PreventForCounter { kind, prevents }
        } else if let Rewrite::PreventAndRemoveCounters(kind, then) = rewrite {
            Change::PreventForRemoval {
                removes: (kind, Removal::ThatMany(then)),
                prevents,
            }
        } else if let Rewrite::PreventAndRemoveOneCounter(kind)
        | Rewrite::PreventAlwaysAndRemoveOneCounter(kind) = rewrite
        {
            Change::PreventForRemoval {
                removes: (kind, Removal::One),
                prevents,
            }
        } else if let (Rewrite::PreventAndTrigger(then), true) = (rewrite, prevents) {
            Change::PreventForTrigger { then }
        } else {
            continue;
        };
        crate::coverage::hit(a);
        add(Candidate {
            key: Key::Ability(to.slot, ability),
            change,
            at: 0,
            shown: Some(to.slot),
        })?;
    }
    Ok(())
}
