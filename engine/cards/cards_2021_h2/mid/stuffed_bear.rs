// Generated from the card store by `just card header`: notes go below the end marker.
//! Stuffed Bear {2}
//! Artifact
//!
//! {2}: This artifact becomes a 4/4 green Bear artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread 9b022907c85d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StuffedBear
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::GREEN),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Bear),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
