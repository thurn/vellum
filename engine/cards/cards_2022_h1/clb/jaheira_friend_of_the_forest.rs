// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaheira, Friend of the Forest {2}{G}
//! Legendary Creature — Human Elf Druid, 2/3
//!
//! Tokens you control have "{T}: Add {G}."
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (unread 5854496f56c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaheiraFriendOfTheForest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Whose(&Players::You), Filter::Token])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
