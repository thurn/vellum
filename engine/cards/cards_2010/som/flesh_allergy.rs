// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh Allergy {2}{B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Destroy target creature. Its controller loses life equal to the number of creatures that died
//! this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshAllergy
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            Effect::LoseLife {
                player: controller_of(target()),
                amount: Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
