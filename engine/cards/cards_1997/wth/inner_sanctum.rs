// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner Sanctum {1}{W}{W}
//! Enchantment
//!
//! Cumulative upkeep—Pay 2 life. (At the beginning of your upkeep, put an age counter on this
//! permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Prevent all damage that would be dealt to creatures you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::InnerSanctum
    .abilities(&[
        Ability::cumulative_upkeep(Cost::of_parts(&[CostPart::Life(2)])),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])))),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
