// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Brute {2}
//! Artifact
//!
//! Indestructible (Damage and effects that say "destroy" don't destroy this artifact.)
//! {3}: This artifact becomes a 2/2 Beast artifact creature until end of turn.
// End of the generated card header.
// Provisional (unread 1a80492bd422, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelBrute
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(
        &[Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Beast),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
