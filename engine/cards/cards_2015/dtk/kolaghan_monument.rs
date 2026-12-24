// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan Monument {3}
//! Artifact
//!
//! {T}: Add {B} or {R}.
//! {4}{B}{R}: This artifact becomes a 4/4 black and red Dragon artifact creature with flying until
//! end of turn.
// End of the generated card header.
// Provisional (unread 2c9c482fd511, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghanMonument
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{4}{B}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::BLACK.union(Colors::RED)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Dragon),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
