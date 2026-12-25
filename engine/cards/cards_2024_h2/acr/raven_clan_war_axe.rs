// Generated from the card store by `just card header`: notes go below the end marker.
//! Raven Clan War-Axe {1}{R}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may search your library and/or graveyard for a card named Eivor,
//! Battle-Ready, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
//! Equipped creature gets +2/+0 and has trample.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenClanWarAxe
    .abilities(&[
        when_enters(&may(
            you(),
            &Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Library, Zone::Graveyard],
                filter: Filter::Named("Eivor, Battle-Ready"),
                count: Amount::Fixed(1),
                found: Found::RevealToHand,
                either: true,
            },
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
