// Generated from the card store by `just card header`: notes go below the end marker.
//! Capenna Express {3}{G}
//! Artifact — Vehicle, 6/6
//!
//! Sacrifice a Treasure: This Vehicle becomes an artifact creature until end of turn.
//! Crew 3 (Tap any number of creatures you control with total power 3 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 3f3c86e64664, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapennaExpress
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Treasure,
        ))]))
        .effect(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::crew(3),
    ])
    .card();
