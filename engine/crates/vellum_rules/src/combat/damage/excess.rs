//! The excess damage an instruction dealt to each permanent, for the instruction after it
//! ([`vellum_card::Amount::ExcessDamage`]).
//!
//! Implements: none. The damage module declares CR 120.10.

use vellum_card::{CounterKind, Keywords, Types};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::Objects;
use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Run, Scene};
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Recipient};
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

/// The excess damage noted as an instruction deals damage, one entry per permanent, that of one token
/// for a stack until [`Excess::keep`]. A game with
/// no card that reads it notes nothing.
pub(crate) struct Excess<L: Layout> {
    noted: Option<Vec<(L::Slot, L::Count)>>,
}

impl<L: Layout> Excess<L> {
    #[inline]
    pub(crate) fn new(t: &GameTable) -> Self {
        Self {
            noted: t.can(Capability::ExcessDamage).then(Vec::new),
        }
    }

    /// What is lethal to `to` from `source` before the damage is dealt, if it is a permanent and
    /// the game reads excess damage. Pass it to [`Excess::note`].
    #[inline]
    pub(crate) fn lethal(
        &self,
        s: &State<L>,
        t: &GameTable,
        source: ObjectRef<L>,
        to: Recipient<L>,
    ) -> Option<Lethal<L>> {
        let noted = self.noted.as_ref()?;
        let first = |to: ObjectRef<L>| !noted.iter().any(|&(slot, _)| slot == to.slot);
        lethal_at_once(s, t, source, to, first)
    }

    /// Notes the damage dealt to a permanent past what was lethal to it. `to` is what was dealt
    /// the damage: damage that an effect dealt to something else instead was not dealt to the
    /// permanent.
    #[inline]
    pub(crate) fn note(
        &mut self,
        lethal: Option<Lethal<L>>,
        dealt: L::Count,
        to: Recipient<L>,
    ) -> Result<(), Full> {
        if let (Some(noted), Some(lethal)) = (&mut self.noted, lethal)
            && to == Recipient::Permanent(lethal.permanent)
        {
            let past = dealt.to_u64().saturating_sub(lethal.amount);
            let past = L::Count::try_from_u64(past).ok_or_else(Full::here)?;
            noted.push((lethal.permanent.slot, past));
        }
        Ok(())
    }

    /// Keeps what was noted for the instructions after this one: for a stack of tokens, the excess
    /// damage of all of them, each of which was dealt as much.
    #[inline]
    pub(crate) fn keep(self, run: &mut Run<'_, '_, L>) {
        if let Some(mut noted) = self.noted {
            for (slot, past) in &mut noted {
                let to = Recipient::Permanent(run.state().object_ref(*slot));
                *past = super::to_each_token(run.state(), to, *past, false);
            }
            run.dealt_excess(noted);
        }
    }
}

/// How much damage was lethal to a permanent before some was dealt to it.
#[derive(Clone, Copy)]
pub(crate) struct Lethal<L: Layout> {
    pub(super) permanent: ObjectRef<L>,
    pub(super) amount: u64,
}

/// What is lethal to `to` from `source` before noncombat damage is dealt to it, in a game with an
/// ability that triggers on excess damage. Pass it to [`offer`]. Combat damage is read for a whole
/// step ([`super::excess_in_combat`]). Damage that several sources deal
/// at once is offered in all instead ([`Shared`]).
#[inline]
pub(super) fn before<L: Layout>(
    game: &Game<'_, L>,
    source: ObjectRef<L>,
    to: Recipient<L>,
    combat: bool,
) -> Option<Lethal<L>> {
    if combat
        || !game.table.listens_anywhere().hears(EventKind::ExcessDamage)
        || game.state.deals_at_once()
    {
        return None;
    }
    lethal(game.state, game.table, source, to)
}

/// Offers a permanent dealt `amount` damage, once it is dealt, to the triggers on excess damage,
/// if that is more than was `lethal` to it.
#[cold]
#[inline(never)]
pub(super) fn offer<L: Layout>(
    game: &mut Game<'_, L>,
    lethal: Lethal<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let excess = amount.to_u64().saturating_sub(lethal.amount);
    if excess == 0 || !game.state.is_current(lethal.permanent) {
        return Ok(());
    }
    let excess = L::Count::try_from_u64(excess).ok_or(Full::here())?;
    layers::refresh(game.state, game.table, game.sink)?;
    crate::stack::trigger::dealt_excess(game.state, game.table, lethal.permanent, excess, false)
}

/// The excess damage the several sources of one instruction deal to each permanent at once, in a
/// game with an ability that triggers on excess damage. While they deal it
/// ([`State::deals_at_once`]), [`before`] offers no source's part, so that a permanent is dealt
/// excess damage once, in the amount that they "together dealt" past what was lethal (see
/// CR 120.10).
///
/// Each source's part is compared with what the parts before it left of the toughness, and the
/// parts past it add up to the whole excess, except where a source has deathtouch
/// (see [CR 120.4a]): "Any amount of damage greater than 1 is excess damage if the source dealing
/// that damage to a creature has deathtouch." Then all but 1 of the total is excess.
///
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
pub(crate) struct Shared<L: Layout> {
    /// What was lethal to the permanent that the next source is about to deal damage to.
    lethal: Option<Lethal<L>>,
    dealt: Vec<Together<L>>,
}

/// What several sources together dealt to one permanent.
struct Together<L: Layout> {
    permanent: ObjectRef<L>,
    total: u64,
    /// The sum of what each source dealt past what was lethal when it did.
    past: u64,
    /// What was lethal before any of it was dealt, in a game with such an effect. A planeswalker that an effect
    /// leaves one loyalty counter ([`vellum_card::Rewrite::LeaveOneLoyalty`]) has that counter for the
    /// next source to remove again, so the parts add up to less than the whole excess.
    lethal: Option<u64>,
    /// Whether it is a creature and a source with deathtouch dealt some of it.
    deathtouch: bool,
}

impl<L: Layout> Shared<L> {
    /// Nothing in a game with no such ability, and no card that asks whether a permanent was dealt
    /// excess damage this turn.
    pub(crate) fn new(t: &GameTable) -> Option<Self> {
        let heard =
            t.listens_anywhere().hears(EventKind::ExcessDamage) || super::excess_this_turn::asks(t);
        heard.then(|| Self {
            lethal: None,
            dealt: Vec::new(),
        })
    }

    /// Reads what is lethal to `to` just before `source` deals damage to it. [`Shared::add`]
    /// follows.
    pub(crate) fn before(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        source: ObjectRef<L>,
        to: Recipient<L>,
    ) {
        let first = |to| !self.dealt.iter().any(|dealt| dealt.permanent == to);
        self.lethal = lethal_at_once(s, t, source, to, first);
    }

    /// Notes that `source` dealt `amount` to `to`.
    pub(crate) fn add(
        &mut self,
        s: &State<L>,
        t: &GameTable,
        source: ObjectRef<L>,
        to: Recipient<L>,
        amount: L::Count,
    ) {
        let before = self.lethal.take();
        let Recipient::Permanent(permanent) = to else {
            return;
        };
        if amount.is_zero() {
            return;
        }
        let amount = amount.to_u64();
        let before = before.filter(|lethal| lethal.permanent == permanent);
        let past = match before {
            Some(lethal) => amount.saturating_sub(lethal.amount),
            // An effect dealt the damage to this permanent instead of the one it was meant for
            // (see CR 614.9), so what was lethal was not read. The damage marked says it.
            None => marked_past(s, t, permanent).min(amount),
        };
        let (keywords, _) = super::source_abilities(s, t, source);
        let deathtouch = keywords.contains(Keywords::DEATHTOUCH)
            && (s.permanent(permanent))
                .is_some_and(|dealt| s.types(t, dealt.slot()).contains(Types::CREATURE));
        if let Some(dealt) = (self.dealt.iter_mut()).find(|dealt| dealt.permanent == permanent) {
            dealt.total = dealt.total.saturating_add(amount);
            dealt.past = dealt.past.saturating_add(past);
            dealt.deathtouch |= deathtouch;
        } else {
            self.dealt.push(Together {
                permanent,
                total: amount,
                past,
                lethal: before
                    .filter(|_| t.can(Capability::LeavesOneLoyalty))
                    .map(|lethal| lethal.amount),
                deathtouch,
            });
        }
    }

    /// Offers each permanent that was dealt excess damage to the triggers on it, once all of the
    /// damage is dealt.
    pub(crate) fn offer(self, s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
        for dealt in self.dealt {
            let past = if dealt.deathtouch {
                dealt.past.max(dealt.total - 1)
            } else {
                dealt.past
            };
            let past =
                (dealt.lethal).map_or(past, |lethal| past.max(dealt.total.saturating_sub(lethal)));
            if past == 0 || !s.is_current(dealt.permanent) {
                continue;
            }
            let past = L::Count::try_from_u64(past).ok_or(Full::here())?;
            layers::rederive(s, t)?;
            super::excess_this_turn::note_shared(s, t, dealt.permanent)?;
            crate::stack::trigger::dealt_excess(s, t, dealt.permanent, past, false)?;
        }
        if super::excess_this_turn::asks(t) {
            super::excess_this_turn::withdraw_unexceeded(s, t);
        }
        Ok(())
    }
}

/// How much more damage is marked on the creature `permanent` than its toughness.
fn marked_past<L: Layout>(s: &State<L>, t: &GameTable, permanent: ObjectRef<L>) -> u64 {
    let Some(permanent) = s.permanent(permanent) else {
        return 0;
    };
    let slot = permanent.slot();
    if !s.types(t, slot).contains(Types::CREATURE) {
        return 0;
    }
    let past = s.object(slot).damage().to_i64()
        - rule_change::lethal_total(s, t, slot, s.toughness(t, slot));
    past.max(0).cast_unsigned()
}

/// The least damage from `source` past which `to` is dealt excess damage (see [CR 120.10]): "If
/// those sources together dealt an amount of damage to a creature greater than lethal damage,
/// excess damage equal to the difference was dealt to that creature. If those sources together
/// dealt an amount of damage to a planeswalker greater than that planeswalker's loyalty before
/// the damage was dealt, excess damage equal to the difference was dealt to that planeswalker.
/// If those sources together dealt an amount of damage to a battle greater than that battle's
/// defense before the damage was dealt, excess damage equal to the difference was dealt to that
/// battle." A permanent with several of those types is dealt "the greatest of the calculated
/// amounts for each of the card types it has", which the least of the three gives.
///
/// Lethal damage to a creature is what its toughness, or its power where a rule change says so
/// ([`rule_change::lethal_total`]), leaves after the damage already marked on
/// it (see [CR 120.4a]): "Any amount of damage greater than 1 is excess damage if the source
/// dealing that damage to a creature has deathtouch."
///
/// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
#[cold]
#[inline(never)]
pub(super) fn lethal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    to: Recipient<L>,
) -> Option<Lethal<L>> {
    let Recipient::Permanent(permanent) = to else {
        return None;
    };
    let slot = s.permanent(permanent)?.slot();
    let (keywords, _) = super::source_abilities(s, t, source);
    let amount = Lasts::of(s, t, slot).lethal(keywords.contains(Keywords::DEATHTOUCH))?;
    Some(Lethal { permanent, amount })
}

/// [`lethal`] of the damage that several sources may deal to `to` at one time, read before any
/// effect replaces the part `source` deals. For the `first` part, a permanent that is healed as it
/// is dealt damage lasts as though none were marked on it ([`Lasts::before_all`]).
fn lethal_at_once<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    to: Recipient<L>,
    first: impl Fn(ObjectRef<L>) -> bool,
) -> Option<Lethal<L>> {
    let mut lethal = lethal(s, t, source, to)?;
    let permanent = lethal.permanent;
    if crate::replacement::heals_prior(s, t, permanent.slot) && first(permanent) {
        let (keywords, _) = super::source_abilities(s, t, source);
        let lasts = Lasts::before_all(s, t, permanent.slot);
        lethal.amount = lasts.lethal(keywords.contains(Keywords::DEATHTOUCH))?;
    }
    Some(lethal)
}

/// How much damage a permanent lasts before it is dealt excess damage: [`lethal`] before the
/// source is known.
#[derive(Clone, Copy)]
pub(super) struct Lasts {
    /// What damage leaves of a creature's toughness.
    creature: Option<i64>,
    /// The fewer of a planeswalker's loyalty counters and a battle's defense counters.
    counters: Option<i64>,
}

impl Lasts {
    pub(super) fn of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Lasts {
        let types = s.types(t, slot);
        let counters = |of, kind| (types.contains(of)).then(|| s.counters_of(slot, kind).to_i64());
        let planeswalker = counters(Types::PLANESWALKER, CounterKind::Loyalty);
        let battle = counters(Types::BATTLE, CounterKind::Defense);
        Lasts {
            creature: types.contains(Types::CREATURE).then(|| {
                rule_change::lethal_total(s, t, slot, s.toughness(t, slot))
                    - s.object(slot).damage().to_i64()
            }),
            counters: planeswalker.into_iter().chain(battle).min(),
        }
    }

    /// [`Lasts::of`] before any of the damage dealt at one time is replaced. A creature that the
    /// damage heals of what is marked on it now ([`vellum_card::Rewrite::DealAndClearPriorDamage`])
    /// lasts for all of its toughness.
    pub(super) fn before_all<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Lasts {
        let mut lasts = Lasts::of(s, t, slot);
        if let Some(left) = &mut lasts.creature
            && crate::replacement::heals_prior(s, t, slot)
        {
            *left += s.object(slot).damage().to_i64();
        }
        lasts
    }

    /// The least damage past which there is excess damage, with a source that has `deathtouch` or
    /// without. None for a permanent that is no creature, planeswalker or battle.
    pub(super) fn lethal(self, deathtouch: bool) -> Option<u64> {
        let creature = (self.creature).map(|left| if deathtouch { left.min(1) } else { left });
        let least = creature.into_iter().chain(self.counters).min()?;
        Some(least.max(0).cast_unsigned())
    }
}

impl<L: Layout> Scene<'_, L> {
    /// The excess damage the last instruction to deal damage dealt to `objects`, in all
    /// ([`vellum_card::Amount::ExcessDamage`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn excess_damage(&self, objects: Objects) -> i64 {
        if self.registers.excess.is_empty() && objects == Objects::TriggeredOn {
            return self.subject.info.amount.to_i64();
        }
        let slots = self.objects(objects);
        (self.registers.excess.iter())
            .filter(|(slot, _)| slots.contains(*slot))
            .map(|(_, past)| past.to_i64())
            .fold(0, i64::saturating_add)
    }
}
