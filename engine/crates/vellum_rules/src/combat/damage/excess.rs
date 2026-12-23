//! The excess damage an instruction dealt to each permanent, for the instruction after it
//! ([`vellum_card::Amount::ExcessDamage`]).
//!
//! Implements: none. The damage module declares CR 120.10.

use vellum_card::{CounterKind, Keywords, Types};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::Objects;
use crate::fixed::Full;
use crate::interpret::{Run, Scene};
use crate::layout::Layout;
use crate::replacement::event::Recipient;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};

/// The excess damage noted as an instruction deals damage, one entry per permanent. A game with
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
        self.noted.as_ref()?;
        lethal(s, t, source, to)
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

    /// Keeps what was noted for the instructions after this one.
    #[inline]
    pub(crate) fn keep(self, run: &mut Run<'_, '_, L>) {
        if let Some(noted) = self.noted {
            run.dealt_excess(noted);
        }
    }
}

/// How much damage was lethal to a permanent before some was dealt to it.
#[derive(Clone, Copy)]
pub(crate) struct Lethal<L: Layout> {
    permanent: ObjectRef<L>,
    amount: u64,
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
/// Lethal damage to a creature is what its toughness leaves after the damage already marked on
/// it (see [CR 120.4a]): "Any amount of damage greater than 1 is excess damage if the source
/// dealing that damage to a creature has deathtouch."
///
/// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
/// [CR 120.4a]: https://yawgatog.com/resources/magic-rules/#R1204a
#[cold]
#[inline(never)]
fn lethal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    to: Recipient<L>,
) -> Option<Lethal<L>> {
    let Recipient::Permanent(permanent) = to else {
        return None;
    };
    let slot = s.permanent(permanent)?.slot();
    let types = s.types(t, slot);
    let counters = |kind| s.counters_of(slot, kind).to_i64();
    let creature = types.contains(Types::CREATURE).then(|| {
        let left = s.toughness(t, slot).to_i64() - s.object(slot).damage().to_i64();
        let (keywords, _) = super::source_abilities(s, t, source);
        if keywords.contains(Keywords::DEATHTOUCH) {
            left.min(1)
        } else {
            left
        }
    });
    let planeswalker =
        (types.contains(Types::PLANESWALKER)).then(|| counters(CounterKind::Loyalty));
    let battle = types
        .contains(Types::BATTLE)
        .then(|| counters(CounterKind::Defense));
    let least = [creature, planeswalker, battle]
        .into_iter()
        .flatten()
        .min()?;
    Some(Lethal {
        permanent,
        amount: least.max(0).cast_unsigned(),
    })
}

impl<L: Layout> Scene<'_, L> {
    /// The excess damage the last instruction to deal damage dealt to `objects`, in all
    /// ([`vellum_card::Amount::ExcessDamage`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn excess_damage(&self, objects: Objects) -> i64 {
        let slots = self.objects(objects);
        (self.registers.excess.iter())
            .filter(|(slot, _)| slots.contains(*slot))
            .map(|(_, past)| past.to_i64())
            .fold(0, i64::saturating_add)
    }
}
