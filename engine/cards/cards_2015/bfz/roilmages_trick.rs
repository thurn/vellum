// Generated from the card store by `just card header`: notes go below the end marker.
//! Roilmage's Trick {3}{U}
//! Instant
//!
//! Converge — Creatures your opponents control get -X/-0 until end of turn, where X is the number
//! of colors of mana spent to cast this spell.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 20ba9249c63c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RoilmagesTrick
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::minus_pt_by(
                &Amount::Paid(PaidAmount::ColorsSpent),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
