// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Keyrune {3}
//! Artifact
//!
//! {T}: Add {W} or {U}.
//! {W}{U}: This artifact becomes a 2/2 white and blue Bird artifact creature with flying until end
//! of turn.
// End of the generated card header.
// Provisional (unread 409559ca6ae9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusKeyrune
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{W}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Bird),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
