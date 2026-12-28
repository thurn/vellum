// Generated from the card store by `just card header`: notes go below the end marker.
//! Glory {3}{W}{W}
//! Creature — Incarnation, 3/3
//!
//! Flying
//! {2}{W}: Choose a color. Creatures you control gain protection from the chosen color until end of
//! turn. Activate only if this card is in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glory
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{W}")))
        .in_graveyard()
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::Color),
            modify(
                permanents(creature_you_control()),
                &[Modification::AddProtection(Protection::ChosenColor)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
