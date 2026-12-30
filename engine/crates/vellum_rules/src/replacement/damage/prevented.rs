//! Damage prevented by an ability with an additional effect that counts it: one of the permanent
//! it would be dealt to, which puts that many counters on the permanent
//! ([`Replaced::DamageToThis`], or only noncombat damage, [`Replaced::NoncombatDamageToThis`]),
//! one that puts a single counter on its own permanent for each
//! source ([`Rewrite::PreventAndPutCounter`]), one of any permanent, which has players mill that many cards
//! ([`Rewrite::PreventAndMill`]) or a multiple of it ([`Rewrite::PreventAndMillTimes`]), or one of the permanent that would deal it, which has two
//! players draw half that many ([`Rewrite::PreventAndBothDrawHalf`]). The controller of each source of
//! damage to a permanent may draw that many ([`Rewrite::PreventAndSourceControllerDraws`]). An ability of the permanent
//! dealt it may instead trigger for that amount ([`Rewrite::PreventAndTrigger`]), or remove up to
//! that many counters from itself and trigger for the number removed
//! ([`Rewrite::PreventAndRemoveCounters`]), and a shield may carry out an effect that reads the
//! amount ([`ShieldFilter::Then`]). The counters that an ability puts instead of damage, which it
//! does not prevent ([`Rewrite::AsCounters`], [`Rewrite::AsCountersOnThis`]), are kept and put with these. So are the life, the
//! counters on what would be dealt the damage and the tokens that an ability gives for each 1
//! damage it prevented ([`Follows`]), and the sacrifices that replace damage
//! ([`Rewrite::InsteadSacrificePermanents`]).
//!
//! [`ShieldFilter::Then`]: crate::state::ShieldFilter::Then
//!
//! Implements: CR 615.5
//!
//! [CR 615.5](https://yawgatog.com/resources/magic-rules/#R6155): "Some prevention effects also
//! include an additional effect, which may refer to the amount of damage that was prevented.
//! The prevention takes place at the time the original event would have happened; the rest of
//! the effect takes place immediately afterward."

mod candidates;
pub(super) use candidates::candidates;
use candidates::of;

use std::num::NonZeroU64;

use vellum_card::{AbilityIx, Amount, Behavior, Effect, FaceIx, Players};
use vellum_kernel::stacks::TriggerBatch as _;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::ObjectAbility;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Dealers, Recipient, ReplacementKind};
use crate::state::{
    AbilityRef, CounterKind, ObjectRef, PendingTrigger, ShieldRider, State, TriggerInfo,
    TriggeredAbility,
};
use crate::table::{Capability, GameTable};

mod follow_ups;
mod one_choice;
mod shield;
mod to_players;
use follow_ups::{change_counters, follow_ups, sacrifices, sources_draw};
pub(super) use one_choice::others_on_this;
pub(super) use shield::lethal_to_each;

use super::{Follows, Key};
use crate::zones::tokens::ReadToken;

/// The most permanents and abilities that damage dealt at one time is kept for in `Small`; one
/// more makes the game continue in `Large`.
const MOST: usize = 8;

/// The counters one ability of a permanent will put on it, or remove from it, for the damage it
/// applied to so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Row<L: Layout> {
    on: ObjectRef<L>,
    /// None for a shield, whose counters are one total with those of another shield like it.
    ability: Option<ObjectAbility>,
    /// The player who puts counters instead of the damage ([`Rewrite::AsCounters`]) or for what was
    /// prevented of it ([`Follows::Counters`]), whose permanent has the ability. None where the ability is one of the permanent `on`.
    instead: Option<Seat>,
    kind: CounterKind,
    change: CounterChange<L>,
    /// For combat damage to a stack of tokens, how much of it is lethal to each. Only the tokens
    /// that were dealt the damage have their counters changed ([`follow_ups::dealt_tokens`]). None
    /// where each permanent in the slot is dealt the whole amount.
    lethal: Option<NonZeroU64>,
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
    /// One for each damage, and its controller creates this token for each
    /// ([`Rewrite::PreventRemoveAndCreateTokens`]).
    ThatManyForTokens(vellum_card::AddedToken),
    /// One for each damage, and each player gets one of this kind for each removed
    /// ([`Rewrite::PreventRemoveAndDistribute`]).
    ThatManyForPlayers(CounterKind),
}

/// Each ability removes one counter or counts damage across simultaneous sources (see CR 510.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum CounterChange<L: Layout> {
    Add,
    RemoveOne,
    /// Removes a counter for each damage. The reflexive ability, if any, triggers this many times
    /// for the number of counters removed.
    RemoveThatMany(Option<(On<L>, u64)>),
    /// Removes a counter for each damage, then gives each player one of this kind for each removed.
    RemoveAndGiveEach(CounterKind),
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
    /// The permanent's controller gains that much life.
    GainLife,
    /// The permanent's controller creates that many of this token, as the permanent's text said it
    /// when it prevented the damage.
    Create(ReadToken),
    /// These players each exile that many from the top of their library.
    ExileTop(PlayerSet),
    /// These players each exile that many cards of their choice from their graveyard.
    ExileFromGraveyard(PlayerSet),
    /// The permanent's controller sacrifices that many permanents.
    Sacrifice,
    /// These players each exile that many cards of their choice from their graveyard, and lose the
    /// game by this ability where it holds fewer.
    ExileFromGraveyardOrLose(PlayerSet, On<L>),
    /// The permanent's controller and this player each draw that many, which is half the damage.
    BothDraw(Seat),
    /// This player, who controls the source of the damage, draws that many.
    Draw(Seat),
    /// This reflexive ability triggers and carries that much, as "When damage is prevented
    /// this way, [effect]" says (see CR 603.12).
    ///
    /// It triggers this many times: once, or for damage other than combat damage once for each
    /// token of the stack dealt it, as each is dealt the amount and has the ability.
    Trigger(On<L>, u64),
    /// The body of this ability is carried out, and reads that much as the amount it carries:
    /// "If damage is prevented this way, [effect]". It never uses the stack. The shield's timestamp
    /// tells it from another of the same card. The body reads as [`vellum_card::Objects::Carried`] the
    /// permanent that would have been dealt the damage, for a shield on it, or the source of the
    /// damage ([`ShieldFilter::Reflects`](crate::state::ShieldFilter::Reflects)).
    CarryOut(On<L>, u16, Option<ObjectRef<L>>),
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

/// The counters to put, and the cards to mill or draw, for damage dealt at one time. The damage of
/// several sources is one event (see CR 510.2), so each ability puts one total once all of it is
/// dealt or prevented ([`Prevented::put`]), and a replacement of counters applies to it once.
pub(crate) struct Prevented<L: Layout> {
    rows: L::Queue<Option<Row<L>>, MOST>,
    cards: L::Queue<Option<Cards<L>>, MOST>,
    /// The permanents whose shield counters' prevention effect removed a counter for this damage
    /// ([`super::Damage::shielded`]), which a redirection may send more of it to.
    shielded: Bitboard<L::Slot>,
    /// The permanents healed of their earlier damage for this damage ([`super::heals_prior`]).
    healed: Bitboard<L::Slot>,
    /// Parts of the damage that go to another recipient than the rest of it does, once every
    /// effect applied to them ([`super::redirect_next`]).
    parted: Vec<super::Damage<L>>,
    /// When each shield, redirection or other change of damage for the next time began that applied to
    /// some of this damage. It applies to all of it, and ends once that is done.
    used_up: Vec<u16>,
    /// The permanents destroyed instead of being dealt damage, once for each effect that says so.
    destroyed: Vec<ObjectRef<L>>,
    /// The tokens of the stack that is dealing the damage now, each of which would deal the
    /// amount being replaced, or 1.
    tokens: u64,
    /// The tokens of that stack that deal the amount being replaced together, or one source.
    pub(super) dealing: Dealers<L>,
    /// What was prevented so far by the abilities that prevent some of all that a source deals.
    pub(super) per_source: super::per_source::Tally<L>,
    /// What each effect prevented of the damage to each player, in a game with an ability that triggers on it
    /// ([`Prevented::count_prevented`]).
    to_players: Vec<(Seat, Key<L::Slot>, L::Count)>,
    /// How many triggered abilities waited for the stack before the damage.
    waiting: usize,
}

impl<L: Layout> Prevented<L> {
    pub(crate) fn new(s: &State<L>) -> Self {
        Self {
            rows: Default::default(),
            cards: Default::default(),
            shielded: Bitboard::EMPTY,
            healed: Bitboard::EMPTY,
            parted: Vec::new(),
            used_up: Vec::new(),
            destroyed: Vec::new(),
            tokens: 1,
            dealing: Dealers::ONE,
            per_source: super::per_source::Tally::NONE,
            to_players: Vec::new(),
            waiting: s.triggers().len(),
        }
    }

    /// An empty list where a permanent now replaces damage or a resolved effect prevents or changes
    /// it, or an ability of the game triggers on damage being prevented, or none, so that a game
    /// without any of them keeps nothing.
    #[inline]
    pub(crate) fn while_replacing(game: &Game<'_, L>) -> Option<Self> {
        let (s, t) = (game.state(), game.table());
        (s.replacing()
            .is_some_and(|r| r.replaces(ReplacementKind::Damage))
            || s.has_damage_effects()
            || t.can(Capability::DamagePrevented))
        .then(|| Self::new(s))
    }

    /// Counts the damage prevented from now on once for each of `tokens`, which one replacement of
    /// the damage of a stack of tokens stands for.
    pub(crate) fn of_tokens(&mut self, tokens: u64) {
        (self.tokens, self.dealing) = (tokens, Dealers::ONE);
    }

    /// Counts the damage prevented from now on as dealt by the tokens `dealers` of a stack together.
    pub(crate) fn of_stack(&mut self, dealers: Dealers<L>) {
        (self.tokens, self.dealing) = (1, dealers);
    }

    /// How many sources deal the amount being replaced together: the tokens of a stack
    /// ([`Prevented::of_stack`]), or 1.
    pub(super) fn sources(&self) -> u64 {
        self.dealing.tokens()
    }

    /// How many tokens of a stack the amount being replaced stands for one of
    /// ([`Prevented::of_tokens`]), or 1.
    pub(super) fn tokens(&self) -> u64 {
        self.tokens
    }

    /// Notes that the shield counters of `on` prevented some of the damage.
    pub(super) fn shield(&mut self, on: ObjectRef<L>) {
        self.shielded.insert(on.slot);
    }

    /// Notes that `on` was healed of the damage marked on it before this damage.
    pub(super) fn healed(&mut self, on: ObjectRef<L>) {
        self.healed.insert(on.slot);
    }

    /// Whether [`Prevented::healed`] noted `on`.
    pub(super) fn has_healed(&self, on: ObjectRef<L>) -> bool {
        self.healed.contains(on.slot)
    }

    /// Notes that the redirection or the shield that began at `timestamp` applied to some of the
    /// damage, and so ends with it.
    pub(super) fn used_up(&mut self, timestamp: u16) {
        if !self.used_up.contains(&timestamp) {
            self.used_up.push(timestamp);
        }
    }

    /// Keeps `part` of the damage, which goes to a recipient of its own, for it to be dealt at the
    /// same time as the rest.
    pub(super) fn part(&mut self, part: super::Damage<L>) {
        if !part.amount.is_zero() {
            self.parted.push(part);
        }
    }

    /// What [`Prevented::used_up`] noted.
    pub(super) fn spent(&self) -> &[u16] {
        &self.used_up
    }

    /// The parts kept since this was last asked, for a caller that deals them with the rest. Any
    /// left are dealt by [`Prevented::put`].
    pub(crate) fn take_parted(&mut self) -> Vec<super::Damage<L>> {
        std::mem::take(&mut self.parted)
    }

    /// Whether the shield counters of `to` already prevented some of the damage.
    pub(crate) fn shielded(&self, to: Recipient<L>) -> bool {
        matches!(to, Recipient::Permanent(r) if self.shielded.contains(r.slot))
    }

    /// Adds `amount` damage that `ability` of `on` applied to, preventable or not (see CR 615.12),
    /// with [`Row::lethal`].
    pub(super) fn add(
        &mut self,
        on: ObjectRef<L>,
        ability: ObjectAbility,
        kind: CounterKind,
        (amount, lethal): (L::Count, Option<NonZeroU64>),
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability: Some(ability),
            instead: None,
            kind,
            change: CounterChange::Add,
            lethal,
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
        self.put_by(on, (by, Some(ability)), kind, (amount, None))
    }

    /// Adds a row of `amount` counters of `kind`, for each token of the stack that would deal the
    /// damage, that `by` puts on the permanent `on`.
    fn put_by(
        &mut self,
        on: ObjectRef<L>,
        (by, ability): (Seat, Option<ObjectAbility>),
        kind: CounterKind,
        (amount, lethal): (L::Count, Option<NonZeroU64>),
    ) -> Result<(), Full> {
        self.row(Row {
            on,
            ability,
            instead: Some(by),
            kind,
            change: CounterChange::Add,
            lethal,
            amount: crate::combat::stacks::scale_damage::<L>(amount, self.tokens),
        })
    }

    /// Adds what `ability` of the permanent in `by` does for the damage `p`, all of which it
    /// prevented.
    pub(super) fn follow(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        follows: Follows,
        p: &super::Damage<L>,
    ) -> Result<(), Full> {
        let s = game.state();
        let (by, you) = (s.object_ref(by), s.controller(by));
        let then = match follows {
            Follows::GainLife => Then::GainLife,
            Follows::Tokens(token) => {
                let words = s.words_of(by.slot);
                Then::Create(ReadToken { token, words })
            }
            Follows::Counters(kind) => {
                return self.counters_on_damaged(game, (you, Some(ability)), kind, p);
            }
        };
        self.then((by, you), ability, then, p.amount)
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
        let sources = self.tokens.checked_mul(self.sources());
        let sources = sources.and_then(L::Count::try_from_u64);
        self.add(by, ability, kind, (sources.ok_or_else(Full::here)?, None))
    }

    /// The counters stay until [`Prevented::put`], so every simultaneous source finds them.
    /// Damage that can't be prevented counts too (see CR 615.12).
    pub(super) fn remove(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        (kind, removal): (CounterKind, Removal),
        p: &super::Damage<L>,
    ) -> Result<(), Full> {
        let (amount, combat) = (p.amount, p.combat);
        let change = match removal {
            Removal::ThatMany(then) => CounterChange::RemoveThatMany(
                then.map(|then| reflexive(game, (by, ability), then, combat)),
            ),
            Removal::ThatManyForTokens(token) => {
                let words = game.state().words_of(by);
                let then = Then::Create(ReadToken { token, words });
                self.for_each_dealt(game, (by, ability), then, (amount, combat))?;
                CounterChange::RemoveThatMany(None)
            }
            Removal::One => CounterChange::RemoveOne,
            Removal::ThatManyForPlayers(kind) => CounterChange::RemoveAndGiveEach(kind),
        };
        self.row(Row {
            on: game.state().object_ref(by),
            ability: Some(ability),
            instead: None,
            kind,
            change,
            lethal: lethal_to_each(game, p),
            amount,
        })
    }

    /// Adds `new` to the row of its permanent and ability.
    fn row(&mut self, new: Row<L>) -> Result<(), Full> {
        let mut rows = self.rows.as_mut_slice().iter_mut().flatten();
        let key = |row: &Row<L>| (row.on, row.ability, row.instead, row.kind);
        if let Some(row) = rows.find(|row| key(row) == key(&new)) {
            // Removing one counter reads the amount only to find which tokens were dealt it.
            if row.lethal.is_some() || !matches!(row.change, CounterChange::RemoveOne) {
                row.amount = row.amount.checked_add(new.amount).ok_or_else(Full::here)?;
            }
            if let (Some(least), Some(other)) = (&mut row.lethal, new.lethal) {
                *least = other.min(*least);
            }
            return Ok(());
        }
        self.rows.push(Some(new))
    }

    /// Adds `amount` damage that `ability` of the permanent in `by` applied to, for `players` to mill `times` that many cards, or to exile them as `cards` says. Damage that can't be prevented counts too (see
    /// CR 615.12).
    pub(super) fn mill(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        ((players, times), cards): ((PlayerSet, u8), super::Taken),
        amount: L::Count,
    ) -> Result<(), Full> {
        let amount = amount.checked_mul(times.into()).ok_or_else(Full::here)?;
        let then = match cards {
            super::Taken::Mill { .. } => Then::Mill(players),
            super::Taken::MillForCounters(kind) => {
                // Each token of a stack puts as many on itself as the damage it would deal.
                let each = L::Count::try_from_u64(amount.to_u64() / self.sources());
                let each = each.ok_or_else(Full::here)?;
                self.add(game.state().object_ref(by), ability, kind, (each, None))?;
                Then::Mill(players)
            }
            super::Taken::ExileTop => Then::ExileTop(players),
            super::Taken::ExileFromGraveyard => Then::ExileFromGraveyard(players),
            super::Taken::ExileFromGraveyardOrLose => {
                let (card, face, ability) =
                    crate::replacement::ability_card(game.state(), game.table(), by, ability);
                let on = On {
                    card,
                    face,
                    ability,
                };
                Then::ExileFromGraveyardOrLose(players, on)
            }
        };
        let s = game.state();
        self.then((s.object_ref(by), s.controller(by)), ability, then, amount)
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
        let each = amount.to_u64() / self.sources();
        let half = L::Count::try_from_u64(each / 2 * self.sources()).ok_or_else(Full::here)?;
        if half.is_zero() {
            return Ok(());
        }
        self.then(by, ability, Then::BothDraw(player), half)
    }

    /// Adds `amount` damage from `source` that `ability` of the permanent `by` prevented, for the
    /// source's controller to draw that many cards. Who that is is read now, as the damage is
    /// prevented, and as the source last existed if it has left (see CR 608.2h). The owner of a card
    /// in another zone draws, as it has no controller.
    pub(super) fn source_draws(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        source: ObjectRef<L>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let s = game.state();
        let player = crate::combat::damage::source_controller(s, source);
        let by = (s.object_ref(by), s.controller(by));
        self.then(by, ability, Then::Draw(player), amount)
    }

    /// Adds `amount` damage that `ability` of the permanent `by` replaced, for its controller to
    /// sacrifice that many permanents.
    pub(super) fn sacrifice(
        &mut self,
        game: &Game<'_, L>,
        (by, ability): (L::Slot, ObjectAbility),
        (amount, combat): (L::Count, bool),
    ) -> Result<(), Full> {
        self.for_each_dealt(game, (by, ability), Then::Sacrifice, (amount, combat))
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

    /// All the damage `to` anything that one shield prevents at one time counts once (see CR 120.4,
    /// CR 615.5). A second shield from the same card has its own timestamp.
    pub(super) fn prevented_by(
        &mut self,
        game: &Game<'_, L>,
        shield: crate::state::ShieldAt<L>,
        (source, to, amount): (ObjectRef<L>, Recipient<L>, L::Count),
    ) -> Result<(), Full> {
        use crate::state::{ShieldFilter, ShieldFollow};
        let s = game.state();
        let on = |face, ability| On {
            card: shield.source,
            face,
            ability,
        };
        let (spell, then) = match shield.shield.filter {
            ShieldFilter::Then(rider) => {
                let carried = match to {
                    Recipient::Permanent(on) => Some(on),
                    Recipient::Player(_) => None,
                };
                return self.shield_rider(&shield, rider, carried, amount);
            }
            ShieldFilter::ByObject(link) => {
                // A player who has left the game gains nothing, and the damage is prevented all
                // the same.
                let Some(you) = shield.player.filter(|&you| s.players().contains(you)) else {
                    return Ok(());
                };
                let rider = ShieldRider {
                    by: Some(link.spell()),
                    face: link.face,
                    ability: link.ability,
                    you,
                };
                return self.shield_rider(&shield, rider, None, amount);
            }
            ShieldFilter::Reflects(link) => {
                // One row for each source, which the rider reads as the object it carries.
                let rider = ShieldRider {
                    by: Some(link.spell),
                    face: link.face,
                    ability: link.ability,
                    you: shield.player.expect("the shield is on its player"),
                };
                return self.shield_rider(&shield, rider, Some(source), amount);
            }
            ShieldFilter::Linked(link)
                if super::shields::other_than(game.table, shield.source, link).is_none() =>
            {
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
            // A player who has left the game gains nothing.
            ShieldFilter::Follows(ShieldFollow::GainLifeBy(you)) if s.players().contains(you) => {
                return self.shield_gain(you, Then::GainLife, amount);
            }
            ShieldFilter::Any
            | ShieldFilter::Source(_)
            | ShieldFilter::SourceOfColors(..)
            | ShieldFilter::FromObject(_)
            | ShieldFilter::Permanents(_)
            | ShieldFilter::OtherPermanents(_)
            | ShieldFilter::Sources(_)
            | ShieldFilter::Linked(_)
            | ShieldFilter::SourceDealsTo(_)
            | ShieldFilter::SourceDealsToPlayer(_)
            | ShieldFilter::Follows(_)
            | ShieldFilter::OfColor(_)
            | ShieldFilter::OfCreatureType(_) => return Ok(()),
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

    /// Adds `amount` damage that `shield` prevented, for the player who made it to carry out the
    /// additional effect of `rider` (see CR 615.5) about the permanent `carried`. Each shield has a
    /// row of its own, for all that it prevents at one time: one source may deal damage to several
    /// recipients, and several sources to one.
    fn shield_rider(
        &mut self,
        shield: &crate::state::ShieldAt<L>,
        rider: ShieldRider<L>,
        carried: Option<ObjectRef<L>>,
        amount: L::Count,
    ) -> Result<(), Full> {
        let on = On {
            card: shield.source,
            face: rider.face,
            ability: rider.ability,
        };
        let then = Then::CarryOut(on, shield.timestamp, carried);
        let mut rows = self.cards.as_mut_slice().iter_mut().flatten();
        if let Some(row) = rows.find(|row| row.then == then) {
            row.amount = row.amount.checked_add(amount).ok_or_else(Full::here)?;
            return Ok(());
        }
        self.cards.push(Some(Cards {
            by: rider.by,
            you: rider.you,
            ability: None,
            then,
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
            let Then::CarryOut(on, ..) = row.then else {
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
    /// A player who is both of the two who draw draws twice. Damage that was parted from the rest
    /// and not dealt with it is dealt first. The effects for the next time that applied to the damage
    /// end before any of that, as what follows is dealt later.
    #[cold]
    #[inline(never)]
    pub(crate) fn put(self, game: &mut Game<'_, L>) -> Result<(), Full> {
        for &timestamp in &self.used_up {
            game.state.end_damage_effect(timestamp);
        }
        self.offer_prevented(game)?;
        for part in &self.parted {
            crate::combat::damage::deal_replaced(game, part)?;
        }
        shield::destroy(game, &self.destroyed)?;
        for row in self.rows.iter().flatten() {
            let Some(permanent) = game.state.permanent(row.on) else {
                continue;
            };
            // The permanent's own ability puts them, so its controller does (see CR 109.5).
            // Counters put instead of damage are put by the controller of the ability that says so.
            let you = (row.instead).unwrap_or_else(|| game.state.controller(permanent.slot()));
            change_counters(game, row, permanent, you)?;
        }
        sacrifices(game, self.cards.as_slice(), self.waiting)?;
        follow_ups(game, self.cards.as_slice())?;
        // In turn order across every ability.
        sources_draw(game, self.cards.as_slice())
    }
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
