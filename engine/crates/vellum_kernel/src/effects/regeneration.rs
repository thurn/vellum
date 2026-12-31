//! Regeneration shields in the Effects store (see [CR 701.19a]): "If the effect of a resolving
//! spell or ability regenerates a permanent, it creates a replacement effect that protects
//! the permanent the next time it would be destroyed this turn."
//!
//! Each shield is one entry on the permanent with the payload [`Payload::Regeneration`],
//! lasting until end of turn. A permanent regenerated twice has two shields, and each
//! destruction uses up one of them. A shield from a static ability (see [CR 701.19b]) replaces
//! every destruction and is used up by none; it would be a rule of the permanent's copiable
//! values rather than an entry here.
//!
//! [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
//! [CR 701.19b]: https://yawgatog.com/resources/magic-rules/#R70119b
//!
//! A shield may name an ability that says what follows when that shield is used: "When it
//! regenerates this way, put a +1/+1 counter on it." It may also keep a player for that ability to
//! name: "When it regenerates this way, that player may draw a card" ([`RegenerationRider`]). The rules
//! carry it out, and it is lost with a shield that expires unused.
//!
//! Implements: none. Stores regeneration shields and consumes them when called by the rules.

use std::cell::Cell;

use crate::ids::Seat;
use crate::layout::{Layout, Small};
use crate::reference::Permanent;
use crate::relayout::Relayout as _;
use crate::stack::{AbilityRef, TriggeredAbility};
use crate::state::State;

use super::{Affects, ContinuousEffect, Kinds, Payload};

/// What follows when a regeneration shield is used
/// ([`vellum_card::Effect::RegenerateThen`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegenerationRider<L: Layout = Small> {
    /// The ability that says what follows.
    pub of: AbilityRef<L, TriggeredAbility>,
    /// The player the ability names as [`vellum_card::Players::ThatPlayer`], fixed as the shield was
    /// made. Two shields of one ability may each keep a different player.
    pub player: Option<Seat>,
}

impl<L: Layout> RegenerationRider<L> {
    /// The same rider in another layout.
    pub(super) fn relayout<M: Layout>(&self) -> RegenerationRider<M> {
        RegenerationRider {
            of: self.of.relayout(),
            player: self.player,
        }
    }
}

impl<L: Layout> State<L> {
    /// Whether a regeneration shield is on `permanent`. With no shield on any permanent, one
    /// AND, which is all that a destruction in a game with no shield pays.
    #[inline]
    pub fn is_shielded(&self, permanent: Permanent<L>) -> bool {
        let affected = Affects::object(permanent.into());
        (self.effects.of(Kinds::REGENERATION).iter())
            .any(|e| matches!(e.payload, Payload::Regeneration(_)) && e.affected == affected)
    }

    /// Whether a regeneration shield is on any permanent: one AND.
    #[inline]
    pub fn has_regeneration_shields(&self) -> bool {
        !self.effects.of(Kinds::REGENERATION).is_empty()
    }

    /// What each regeneration shield on `permanent` does as it is used, in the order the shields
    /// began: its rider, or `None` for a shield that only regenerates.
    pub fn regeneration_shields(
        &self,
        permanent: Permanent<L>,
    ) -> impl Iterator<Item = Option<RegenerationRider<L>>> + '_ {
        let affected = Affects::object(permanent.into());
        (self.effects.of(Kinds::REGENERATION).iter()).filter_map(move |e| {
            if let Payload::Regeneration(then) = e.payload
                && e.affected == affected
            {
                Some(then)
            } else {
                None
            }
        })
    }

    /// Uses up the earliest regeneration shield on `permanent` that does `then` as it is used, as
    /// it replaces a destruction (see [CR 701.19a]): "The next time [permanent] would be destroyed
    /// this turn, instead remove all damage marked on it and its controller taps it." Returns
    /// whether there was one to use up.
    ///
    /// [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
    pub fn use_regeneration_shield(
        &mut self,
        permanent: Permanent<L>,
        then: Option<RegenerationRider<L>>,
    ) -> bool {
        let affected = Affects::object(permanent.into());
        let shield = |e: &ContinuousEffect<L>| {
            e.payload == Payload::Regeneration(then) && e.affected == affected
        };
        let Some(earliest) = self.effects.of(Kinds::REGENERATION).iter().position(shield) else {
            return false;
        };
        // `end` visits the entries in order, so counting them finds the earliest shield.
        let at = Cell::new(0);
        let done = self.effects.end(|_| {
            let i = at.replace(at.get() + 1);
            i != earliest
        });
        self.settle_ended(done);
        true
    }
}
