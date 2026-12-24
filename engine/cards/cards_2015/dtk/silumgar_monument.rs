// Generated from the card store by `just card header`: notes go below the end marker.
//! Silumgar Monument {3}
//! Artifact
//!
//! {T}: Add {U} or {B}.
//! {4}{U}{B}: This artifact becomes a 4/4 blue and black Dragon artifact creature with flying until
//! end of turn.
// End of the generated card header.
// Provisional (unread d5ae7d253704, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilumgarMonument
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{4}{U}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::BLUE.union(Colors::BLACK)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
