// Generated from the card store by `just card header`: notes go below the end marker.
//! Chimeric Staff {4}
//! Artifact
//!
//! {X}: This artifact becomes an X/X Construct artifact creature until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChimericStaff
    .abilities(
        &[Ability::activated(Cost::mana(mana("{X}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::X, &Amount::X),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Construct),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
