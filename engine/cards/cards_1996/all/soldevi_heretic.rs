// Generated from the card store by `just card header`: notes go below the end marker.
//! Soldevi Heretic {2}{U}
//! Creature — Human Cleric, 2/2
//!
//! {W}, {T}: Prevent the next 2 damage that would be dealt to target creature this turn. Target
//! opponent may draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoldeviHeretic
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .targeting(&[TargetSpec::creature(), TargetSpec::opponent()])
            .effect(&sequence(&[
                prevent_next_damage(Recipients::Permanents(target()), 2),
                may(nth_target_player(1), &draw(nth_target_player(1), 1)),
            ]))],
    )
    .card();
