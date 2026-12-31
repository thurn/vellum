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
//! damage it prevented ([`Follows`]), the sacrifices that replace damage
//! ([`Rewrite::InsteadSacrificePermanents`]), and the opponents who gain control of permanents that
//! would be dealt damage ([`Rewrite::PreventAndGiveToOpponent`]).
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
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;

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
mod given;
mod one_choice;
mod rows;
mod shield;
mod shuffled;
mod to_players;
use follow_ups::{change_counters, deal_aside, follow_ups, sacrifices, sources_draw};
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
    /// One for each damage prevented, which is no more than the counters that no damage dealt at
    /// the same time has claimed ([`Rewrite::PreventOnePerCounterRemoved`]).
    EachPrevented,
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
    /// The damage that spells deal because of this damage, each at the same time as it and with every
    /// effect applied to it ([`super::by_maker`]).
    aside: Vec<super::Damage<L>>,
    /// When each shield, redirection or other change of damage for the next time began that applied to
    /// some of this damage. It applies to all of it, and ends once that is done.
    used_up: Vec<u16>,
    /// The permanents destroyed instead of being dealt damage, once for each effect that says so.
    destroyed: Vec<ObjectRef<L>>,
    /// The permanents whose owners shuffle them into their libraries for the damage they were to be
    /// dealt.
    shuffled: Vec<shuffled::Away<L>>,
    /// The permanents an opponent gains control of for the damage they were to be dealt.
    given: Vec<given::Given<L>>,
    /// The tokens of the stack that is dealing the damage now, each of which would deal the
    /// amount being replaced, or 1.
    tokens: u64,
    /// The tokens of that stack that deal the amount being replaced together, or one source.
    pub(super) dealing: Dealers<L>,
    /// What was prevented so far by the abilities that prevent some of all that a source deals.
    pub(super) per_source: super::per_source::Tally<L>,
    /// What players were asked about being dealt damage in place of creatures.
    pub(super) taking: super::may_take::Taking<L>,
    /// What a player kept of each shield or redirection of a limited amount for damage that is not
    /// replaced yet ([`super::limited`]).
    pub(super) kept: Vec<super::limited::Kept<L>>,
    /// The damage that each shield for the next time was chosen for, until it is replaced.
    pub(super) awaited: Vec<super::limited::Awaited<L>>,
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
            aside: Vec::new(),
            used_up: Vec::new(),
            destroyed: Vec::new(),
            shuffled: Vec::new(),
            given: Vec::new(),
            tokens: 1,
            dealing: Dealers::ONE,
            per_source: super::per_source::Tally::NONE,
            taking: super::may_take::Taking::NONE,
            kept: Vec::new(),
            awaited: Vec::new(),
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

    /// Begins replacing the damage that a spell deals because of the damage being replaced
    /// ([`super::by_maker`]). It is that of one source. Returns what [`Prevented::end_aside`] takes back.
    pub(super) fn begin_aside(&mut self) -> (u64, Dealers<L>, usize) {
        let before = (self.tokens, self.dealing, self.parted.len());
        self.of_stack(Dealers::ONE);
        before
    }

    /// Keeps `damage`, with every part of it that was parted from it since `before`, to deal with the
    /// damage that is being replaced ([`Prevented::put`]).
    pub(super) fn end_aside(
        &mut self,
        (tokens, dealing, parted): (u64, Dealers<L>, usize),
        damage: super::Damage<L>,
    ) {
        (self.tokens, self.dealing) = (tokens, dealing);
        self.aside.push(damage);
        self.aside.extend(self.parted.drain(parted..));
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
                let back = super::shields::dealt_back_to(s, game.table, shield.source, rider);
                let Some(player) = back else {
                    return Ok(());
                };
                let to = Recipient::Player(player);
                (rider.spell(), Then::Deal(shield.timestamp, None, to))
            }
            // A player who has left the game gains nothing.
            ShieldFilter::Follows(ShieldFollow::GainLifeBy(you)) if s.players().contains(you) => {
                return self.shield_gain(you, Then::GainLife, amount);
            }
            // "Whenever damage from a black or red source is prevented this way, you gain that
            // much life": the source's colors are read now (see CR 615.5).
            ShieldFilter::Source(chosen)
                if let Some(you) = shield.player.filter(|&you| s.players().contains(you))
                    && super::shields::gains_for::<L>(game.table, shield.source, chosen)
                        .is_some_and(|colors| {
                            let of_color = vellum_card::Filter::Colors(colors);
                            super::accepts_source(
                                s,
                                game.table,
                                of_color,
                                source,
                                you,
                                &vellum_card::Words::NONE,
                            )
                        }) =>
            {
                return self.shield_gain(you, Then::GainLife, amount);
            }
            ShieldFilter::Any
            | ShieldFilter::CreatedBy(_)
            | ShieldFilter::Targeting { .. }
            | ShieldFilter::Source(_)
            | ShieldFilter::SourceOfColors(..)
            | ShieldFilter::FromObject(_)
            | ShieldFilter::Permanents(_)
            | ShieldFilter::OtherPermanents(_)
            | ShieldFilter::InCombatWith(..)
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
        for damage in &self.aside {
            deal_aside(game, damage)?;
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
        shuffled::put(game, &self.shuffled)?;
        given::put(game, &self.given)?;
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
