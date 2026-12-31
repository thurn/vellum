// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismatic Circle {2}{W}
//! Enchantment
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! As this enchantment enters, choose a color.
//! {1}: The next time a source of your choice of the chosen color would deal damage to you this
//! turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN: Filter = Filter::Chosen(ChosenKind::Color);

pub static CARD: CardDef = Printed::PrismaticCircle
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::activated(Cost::mana(mana("{1}")))
            .effect(&prevent_next_damage_from_chosen_source(you(), &CHOSEN)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
