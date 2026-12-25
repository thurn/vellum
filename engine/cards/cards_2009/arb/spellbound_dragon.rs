// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbound Dragon {3}{U}{R}
//! Creature — Dragon, 3/5
//!
//! Flying
//! Whenever this creature attacks, draw a card, then discard a card. This creature gets +X/+0 until
//! end of turn, where X is the discarded card's mana value.
// End of the generated card header.
// Provisional (unread 0ba41d653699, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellboundDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .where_x()
        .joined(&[vellum_card::Join::Then])
        .effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ManaValue(those()),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
