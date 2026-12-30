// Generated from the card store by `just card header`: notes go below the end marker.
//! Wishmonger {3}{W}
//! Creature — Unicorn Monger, 3/3
//!
//! {2}: Target creature gains protection from the color of its controller's choice until end of
//! turn. Any player may activate this ability.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wishmonger
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .any_player()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            choose_value(controller_of(target()), ChosenKind::Color),
            modify(
                target(),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
