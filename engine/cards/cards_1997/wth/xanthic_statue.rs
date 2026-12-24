// Generated from the card store by `just card header`: notes go below the end marker.
//! Xanthic Statue {8}
//! Artifact
//!
//! {5}: Until end of turn, this artifact becomes an 8/8 Golem artifact creature with trample.
// End of the generated card header.
// Provisional (unread 5120d04bbac0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XanthicStatue
    .abilities(
        &[Ability::activated(Cost::mana(mana("{5}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(8)),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Golem),
            ],
            Duration::EndOfTurn,
        ))],
    )
    .card();
