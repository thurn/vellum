// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm of Souls {4}{W}{W}
//! Sorcery
//!
//! Return all creature cards from your graveyard to the battlefield. Each of them is a 1/1 Spirit
//! with flying in addition to its other types. Exile Storm of Souls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RETURNED: PutOnto = PutOnto {
    objects: cards_in(Zone::Graveyard, &Players::You, creature()),
    under: Some(Players::You),
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[
        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
        Modification::AddSubtype(Subtype::Spirit),
        Modification::AddKeywords(Keywords::FLYING),
    ],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::StormOfSouls
    .abilities(&[
        Ability::spell().effect(&sequence(&[put_onto_battlefield(&RETURNED), exile(this())]))
    ])
    .card();
