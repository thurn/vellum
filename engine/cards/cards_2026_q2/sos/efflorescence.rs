// Generated from the card store by `just card header`: notes go below the end marker.
//! Efflorescence {2}{G}
//! Instant
//!
//! Put two +1/+1 counters on target creature.
//! Infusion — If you gained life this turn, that creature also gains trample and indestructible
//! until end of turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Efflorescence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            if_then(
                you_gained_life_at_least(1),
                &modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE),
                    )],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::last(0, "Infusion")])
    .card();
