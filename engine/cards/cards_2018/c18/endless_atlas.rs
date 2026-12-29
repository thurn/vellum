// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Atlas {2}
//! Artifact
//!
//! {2}, {T}: Draw a card. Activate only if you control three or more lands with the same name.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndlessAtlas
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::ShareNameAtLeast {
                among: &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                count: 3,
            })
            .effect(&draw(you(), 1))],
    )
    .card();
