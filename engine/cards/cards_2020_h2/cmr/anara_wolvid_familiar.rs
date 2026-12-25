// Generated from the card store by `just card header`: notes go below the end marker.
//! Anara, Wolvid Familiar {3}{G}
//! Legendary Creature — Wolf Beast, 4/4
//!
//! During your turn, commanders you control have indestructible. (Effects that say "destroy" don't
//! destroy them. A creature with indestructible can't be destroyed by damage.)
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread ec0928d9acf8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnaraWolvidFamiliar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Commander,
            ])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
