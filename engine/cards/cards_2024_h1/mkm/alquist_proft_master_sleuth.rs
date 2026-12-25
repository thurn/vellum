// Generated from the card store by `just card header`: notes go below the end marker.
//! Alquist Proft, Master Sleuth {1}{W}{U}
//! Legendary Creature — Human Detective, 3/3
//!
//! Vigilance
//! When Alquist Proft enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! {X}{W}{U}{U}, {T}, Sacrifice a Clue: You draw X cards and gain X life.
// End of the generated card header.
// Provisional (unread 3ec11a14fd02, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::AlquistProftMasterSleuth
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&investigate()),
        Ability::activated(Cost::of(
            mana("{X}{W}{U}{U}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Clue)),
            ],
        ))
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card()
    .creating(&[&crate::tokens::CLUE]);
