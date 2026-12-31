// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Control {1}{U}{U}
//! Enchantment
//!
//! Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! Pay 2 life or {2}: Counter target red or green spell. Any player may activate this ability.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalControl
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{2}"))),
        Ability::activated(Cost::part(&CostPart::OneOf(&[
            Cost::part(&CostPart::Life(2)),
            Cost::mana(mana("{2}")),
        ])))
        .any_player()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::GREEN)]),
        ))
        .effect(&counter(target())),
    ])
    .card();
