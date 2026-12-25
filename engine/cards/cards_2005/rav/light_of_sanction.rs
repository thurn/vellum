// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of Sanction {1}{W}{W}
//! Enchantment
//!
//! Prevent all damage that would be dealt to creatures you control by sources you control.
// End of the generated card header.
// Provisional (unread b46a051abfbe, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::LightOfSanction
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Whose(&Players::You),
            to: Some(Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
