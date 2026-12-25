// Generated from the card store by `just card header`: notes go below the end marker.
//! Tapestry of the Ages {4}
//! Artifact
//!
//! {2}, {T}: Draw a card. Activate only if you've cast a noncreature spell this turn.
// End of the generated card header.
// Provisional (unread 78d48bf5f177, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TapestryOfTheAges
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&draw(you(), 1))],
    )
    .card();
