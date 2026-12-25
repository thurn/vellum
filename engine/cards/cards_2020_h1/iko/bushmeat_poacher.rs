// Generated from the card store by `just card header`: notes go below the end marker.
//! Bushmeat Poacher {3}{B}
//! Creature — Human Soldier, 2/4
//!
//! {1}, {T}, Sacrifice another creature: You gain life equal to the sacrificed creature's
//! toughness. Draw a card.
// End of the generated card header.
// Provisional (unread 53ba542f76d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BushmeatPoacher
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
    ))
    .joined(&[vellum_card::Join::Stop])
    .effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
        },
        draw(you(), 1),
    ]))])
    .card();
