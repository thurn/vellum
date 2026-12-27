//! A target player or planeswalker with the creatures of that player or of that planeswalker's
//! controller ([`vellum_card::Recipients::TargetAndCreatures`]).
//!
//! Implements: none. The damage module declares the rules of dealing damage (see CR 120.1).

use vellum_card::{Filter, Objects, Players, SpecIx, Types, Zone};

use super::Scene;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::layout::Layout;

impl<L: Layout> Scene<'_, L> {
    /// The player the target of `spec` is, if it is one, and the permanents dealt damage with them:
    /// the target if it is a permanent, and the creatures controlled by the player it is or by the
    /// player who controls it. All of them are found before any is dealt damage, so a planeswalker
    /// that is a creature is among them once. A target that is illegal by now names nobody (see
    /// [CR 608.2b]): "Illegal targets, if any, won't be affected by parts of a resolving spell's
    /// effect for which they're illegal."
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[cold]
    #[inline(never)]
    pub(crate) fn target_and_creatures(&self, spec: SpecIx) -> (PlayerSet, Bitboard<L::Slot>) {
        let (players, target, creatures) = self.target_and_creatures_split(spec);
        (players, target | creatures)
    }

    /// Splits [`Self::target_and_creatures`] into the targeted players, the targeted permanent
    /// (if any), and the creatures controlled by that player or by that permanent's controller, so
    /// [`crate::combat::damage::split::target_and_creatures`] can deal different amounts to the
    /// primary target and to the creatures.
    #[cold]
    #[inline(never)]
    pub(crate) fn target_and_creatures_split(
        &self,
        spec: SpecIx,
    ) -> (PlayerSet, Bitboard<L::Slot>, Bitboard<L::Slot>) {
        let target = self.objects(Objects::Target(spec));
        let whose = if target.is_empty() {
            Players::Target(spec)
        } else {
            Players::ControllerOf(Objects::Target(spec))
        };
        let theirs = self.zone_of(whose, Zone::Battlefield);
        let creatures = self.passing(theirs, Filter::Types(Types::CREATURE));
        (self.players(Players::Target(spec)), target, creatures)
    }
}
