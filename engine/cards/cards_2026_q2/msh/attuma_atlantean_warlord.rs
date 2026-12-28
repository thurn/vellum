// Generated from the card store by `just card header`: notes go below the end marker.
//! Attuma, Atlantean Warlord {2}{U}{U}
//! Legendary Creature — Merfolk Warrior Villain, 3/4
//!
//! Other Merfolk you control get +1/+1.
//! Whenever one or more Merfolk you control attack a player, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttumaAtlanteanWarlord
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Merfolk),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Merfolk),
                    Declared::at_least(1).at_player(),
                )
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();
