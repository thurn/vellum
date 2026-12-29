// Generated from the card store by `just card header`: notes go below the end marker.
//! Foolish Fate {2}{B}
//! Instant
//!
//! Destroy target creature.
//! Infusion — If you gained life this turn, that creature's controller loses 3 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoolishFate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                you_gained_life_at_least(1),
                &lose_life(its_controller(), 3),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::last(0, "Infusion")])
    .card();
