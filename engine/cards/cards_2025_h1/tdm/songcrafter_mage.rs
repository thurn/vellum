// Generated from the card store by `just card header`: notes go below the end marker.
//! Songcrafter Mage {G}{U}{R}
//! Creature — Human Bard, 3/2
//!
//! Flash
//! When this creature enters, target instant or sorcery card in your graveyard gains harmonize
//! until end of turn. Its harmonize cost is equal to its mana cost. (You may cast that card from
//! your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by
//! {X}, where X is its power. Then exile the spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SongcrafterMage
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            yours(),
        ])))
        .effect(&gain_harmonize(target()))])
    .card();
