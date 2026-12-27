// Generated from the card store by `just card header`: notes go below the end marker.
//! Wanderwine Prophets {4}{U}{U}
//! Creature — Merfolk Wizard, 4/4
//!
//! Champion a Merfolk (When this enters, sacrifice it unless you exile another Merfolk you control.
//! When this leaves the battlefield, that card returns to the battlefield.)
//! Whenever this creature deals combat damage to a player, you may sacrifice a Merfolk. If you do,
//! take an extra turn after this one.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderwineProphets
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Subtype(Subtype::Merfolk),
        })),
        Ability::champion_return(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Merfolk), 1),
            ),
            if_then(Condition::Did, &extra_turn(you())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
