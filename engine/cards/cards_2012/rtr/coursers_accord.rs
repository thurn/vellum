// Generated from the card store by `just card header`: notes go below the end marker.
//! Coursers' Accord {4}{G}{W}
//! Sorcery
//!
//! Create a 3/3 green Centaur creature token, then populate. (Create a token that's a copy of a
//! creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Coursers' Accord
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::CoursersAccord
    .abilities(&[
        Ability::spell().effect(&sequence(&[create_tokens(you(), &CENTAUR, 1), populate()]))
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&CENTAUR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::CoursersAccord;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Coursers' Accord populates the Centaur it just made")
                .hand(P0, &[CARD_NAME])
                .battlefield(
                    P0,
                    &[
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.casts(CARD_NAME),
                    Resolve,
                    ME.controls("Centaur Token", 2),
                ]),
        ];
}
