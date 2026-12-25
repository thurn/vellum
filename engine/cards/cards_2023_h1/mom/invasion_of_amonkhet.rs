// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Amonkhet {1}{U}{B}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, each player mills three cards, then each opponent discards a card and
//! you draw a card. (To mill three cards, a player puts the top three cards of their library into
//! their graveyard.)
//!
//! Lazotep Convert
//! Creature — Zombie, 4/4
//!
//! You may have this creature enter as a copy of any creature card in a graveyard, except it's a
//! 4/4 black Zombie in addition to its other colors and types.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ColorWords;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfAmonkhet,
    PrintedShape::InvasionOfAmonkhet,
    &[
        Printed::InvasionOfAmonkhet.abilities(&[
            Ability::siege(),
            when_enters(&sequence(&[
                mill(each_player(), 3),
                discard(each_opponent(), 1),
                draw(you(), 1),
            ])),
        ]),
        Printed::LazotepConvert
            .abilities(&[Ability::replacing(&Replacement::enter_as_copy_of_card(
                &creature(),
                Some(ExceptIx::new(0)),
                None,
            ))])
            .excepts(&[CopyException(&[
                CopyChange::PowerToughness(4, 4),
                CopyChange::AddColors(ColorWords::new(Colors::BLACK)),
                CopyChange::AddSubtype(Subtype::Zombie),
            ])]),
    ],
);
