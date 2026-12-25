// Generated from the card store by `just card header`: notes go below the end marker.
//! Mark of Asylum {1}{W}
//! Enchantment
//!
//! Prevent all noncombat damage that would be dealt to creatures you control.
// End of the generated card header.
// Provisional (unread a949c4a85af2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::MarkOfAsylum
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))),
            combat: Some(false),
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
