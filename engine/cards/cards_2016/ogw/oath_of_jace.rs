// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Jace {2}{U}
//! Legendary Enchantment
//!
//! When Oath of Jace enters, draw three cards, then discard two cards.
//! At the beginning of your upkeep, scry X, where X is the number of planeswalkers you control.
// End of the generated card header.
// Provisional (unread 365572c11d3d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathOfJace
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 3), discard(you(), 2)])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .where_x()
            .effect(&Effect::Scry {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
