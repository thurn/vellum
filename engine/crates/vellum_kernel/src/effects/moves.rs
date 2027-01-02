//! What a zone-change replacement in the Effects store does ([`super::Payload::Move`]).
//!
//! Implements: none. Names the replacements, which the rules apply as an object moves.

use vellum_card::CounterKind;

use super::{Affects, Kinds, Payload};
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::state::State;

/// A replacement of where an object goes
/// (see [CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
/// word 'instead' are replacement effects."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MoveReplacement {
    /// "If it would be put into a graveyard, exile it instead."
    ExileInsteadOfGraveyard,
    /// "If that spell would be put into a graveyard, put it on the bottom of its owner's library
    /// instead."
    BottomInsteadOfGraveyard,
    /// What paying a flashback cost does to the spell
    /// (see [CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "If the flashback
    /// cost was paid, exile this card instead of putting it anywhere else any time it would
    /// leave the stack."
    Flashback,
    /// "If it would leave the battlefield, exile it instead of putting it anywhere else", as
    /// unearth (see [CR 702.84a](https://yawgatog.com/resources/magic-rules/#R70284a)) and Whip of
    /// Erebos say of the permanent they return: "If it would leave the battlefield, exile it
    /// instead of putting it anywhere else."
    ExileInsteadOfLeaving,
    /// Rebound that an effect gave a spell (`vellum_card`'s `StackEffect::GainsRebound`). It
    /// replaces only where the spell goes as it resolves (see [CR 702.88a]): "instead of putting
    /// it into your graveyard as it resolves, exile it". The rules read it there, so any other
    /// move of the spell leaves it out.
    ///
    /// [CR 702.88a]: https://yawgatog.com/resources/magic-rules/#R70288a
    Rebound,
    /// An effect has the spell exiled as it resolves, and it then becomes plotted
    /// (`vellum_card`'s `StackEffect::PlotAsResolves`). As [`MoveReplacement::Rebound`] does, it
    /// replaces only where the spell goes as it resolves, and the rules read it there.
    PlotAsResolves,
    /// "If you do, it enters tapped", of a spell cast under a casting permission: the permanent it
    /// becomes enters tapped (see CR 614.1c). It moves the spell nowhere else, and the rules read
    /// it as the permanent spell resolves.
    EntersTapped,
    /// An effect has the spell exiled as it resolves, and its card then returns to its owner's
    /// hand at the next end step (`vellum_card`'s `StackEffect::ExileAndReturnAtEndStep`). The
    /// rules read it as the spell resolves, as they do [`MoveReplacement::PlotAsResolves`].
    ExileAndReturnAtEndStep,
    /// An effect has the spell put into its owner's hand as it resolves (`vellum_card`'s
    /// `KeywordEffect::NextResolveToHand`). The rules read it as the spell resolves, as they do
    /// [`MoveReplacement::PlotAsResolves`].
    HandAsResolves,
    /// An effect has the spell exiled with a counter of this kind on it as it resolves
    /// (`vellum_card`'s `StackEffect::ExileOnResolveWith`). The rules read it as the spell
    /// resolves, as they do [`MoveReplacement::PlotAsResolves`].
    ExileWithCounterAsResolves(CounterKind),
    /// An effect has the spell exiled with this many time counters on it as it resolves, and its
    /// card then has suspend (`vellum_card`'s `StackEffect::SuspendAsResolves`). The rules read it
    /// as the spell resolves, as they do [`MoveReplacement::PlotAsResolves`].
    SuspendAsResolves(u8),
}

/// Where a spell goes instead because of the permission it was cast under
/// ([`super::Permission::replacement`]): the one [`MoveReplacement`] of the same name, which starts
/// as the spell is cast. The other replacements are of no permission, and leaving them out keeps a
/// permission's entry of the store within its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CastReplacement {
    /// [`MoveReplacement::ExileInsteadOfGraveyard`].
    ExileInsteadOfGraveyard,
    /// [`MoveReplacement::BottomInsteadOfGraveyard`].
    BottomInsteadOfGraveyard,
    /// [`MoveReplacement::Flashback`].
    Flashback,
}

impl From<CastReplacement> for MoveReplacement {
    fn from(replacement: CastReplacement) -> MoveReplacement {
        match replacement {
            CastReplacement::ExileInsteadOfGraveyard => MoveReplacement::ExileInsteadOfGraveyard,
            CastReplacement::BottomInsteadOfGraveyard => MoveReplacement::BottomInsteadOfGraveyard,
            CastReplacement::Flashback => MoveReplacement::Flashback,
        }
    }
}

impl<L: Layout> State<L> {
    /// The latest grant of "if this creature would die, exile it instead." A separate
    /// effect that exiles it this turn works even if the creature loses its abilities,
    /// so in that case the grant's timestamp is irrelevant (see CR 613.1f).
    pub fn dying_grant(&self, object: ObjectRef<L>) -> Option<u16> {
        let mut latest = None;
        for effect in self.effects.of(Kinds::MOVE) {
            if effect.affected == Affects::object(object)
                && effect.payload == Payload::Move(MoveReplacement::ExileInsteadOfGraveyard)
            {
                if effect.duration != crate::store::Duration::Indefinite {
                    return None;
                }
                latest = Some(effect.timestamp);
            }
        }
        latest
    }

    /// The card whose effect has `spell` become plotted as it resolves
    /// ([`MoveReplacement::PlotAsResolves`]), the first of several, or none. With no replacement
    /// live on any object, one AND.
    #[inline]
    pub fn plots_as_resolves(&self, spell: ObjectRef<L>) -> Option<L::Card> {
        self.marked_by(spell, MoveReplacement::PlotAsResolves)
    }

    /// The card whose effect has `spell` exiled as it resolves and returned later
    /// ([`MoveReplacement::ExileAndReturnAtEndStep`]), the first of several, or none.
    #[inline]
    pub fn returns_as_resolves(&self, spell: ObjectRef<L>) -> Option<L::Card> {
        self.marked_by(spell, MoveReplacement::ExileAndReturnAtEndStep)
    }

    /// The card whose effect has `spell` put into its owner's hand as it resolves
    /// ([`MoveReplacement::HandAsResolves`]), the first of several, or none.
    #[inline]
    pub fn to_hand_as_resolves(&self, spell: ObjectRef<L>) -> Option<L::Card> {
        self.marked_by(spell, MoveReplacement::HandAsResolves)
    }

    /// The card whose effect has `spell` exiled instead of put into a graveyard
    /// ([`MoveReplacement::ExileInsteadOfGraveyard`]), the first of several, or none.
    #[inline]
    pub fn exiles_instead_of_graveyard(&self, spell: ObjectRef<L>) -> Option<L::Card> {
        self.marked_by(spell, MoveReplacement::ExileInsteadOfGraveyard)
    }

    /// The card whose effect gave `spell` rebound ([`MoveReplacement::Rebound`]), the first of
    /// several, or none.
    #[inline]
    pub fn rebounds_as_resolves(&self, spell: ObjectRef<L>) -> Option<L::Card> {
        self.marked_by(spell, MoveReplacement::Rebound)
    }

    /// Each effect that has `spell` exiled with counters on it as it resolves
    /// ([`MoveReplacement::ExileWithCounterAsResolves`], [`MoveReplacement::SuspendAsResolves`]):
    /// the card whose effect it is, and the replacement. With no replacement live on any object,
    /// one AND.
    #[inline]
    pub fn exiled_with_counters_as_resolves(
        &self,
        spell: ObjectRef<L>,
    ) -> impl Iterator<Item = (L::Card, MoveReplacement)> {
        let affected = Affects::object(spell);
        (self.effects.of(Kinds::MOVE).iter()).filter_map(move |e| {
            if let Payload::Move(replacement) = e.payload
                && e.affected == affected
                && matches!(
                    replacement,
                    MoveReplacement::ExileWithCounterAsResolves(_)
                        | MoveReplacement::SuspendAsResolves(_)
                )
            {
                Some((e.source, replacement))
            } else {
                None
            }
        })
    }

    /// The source of the first effect that puts `replacement` on `spell`.
    #[inline]
    fn marked_by(&self, spell: ObjectRef<L>, replacement: MoveReplacement) -> Option<L::Card> {
        let affected = Affects::object(spell);
        (self.effects.of(Kinds::MOVE).iter())
            .find(|e| e.payload == Payload::Move(replacement) && e.affected == affected)
            .map(|e| e.source)
    }
}
