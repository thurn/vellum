// Generated from the card store by `just card header`: notes go below the end marker.
//! Royal Decree {2}{W}{W}
//! Enchantment
//!
//! Cumulative upkeep {W} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Whenever a Swamp, Mountain, black permanent, or red permanent becomes tapped, this enchantment
//! deals 1 damage to that permanent's controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DECREED: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Mountain),
    Filter::Colors(Colors::BLACK),
    Filter::Colors(Colors::RED),
]);

const DECREED_TAP: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(DECREED));

pub static CARD: CardDef = Printed::RoyalDecree
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{W}"))),
        Ability::triggered(&DECREED_TAP)
            .effect(&deal_damage_to(controller_of(Objects::TriggeredOn), 1)),
    ])
    .card();
