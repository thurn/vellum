// Generated from the card store by `just card header`: notes go below the end marker.
//! Holo-Engineer {2}{G}{G}
//! Creature — Human Artificer, 3/3
//!
//! When this creature enters, create a 3/3 colorless Illusion artifact creature token.
//! If one or more tokens would be created under your control, that many 3/3 colorless Illusion
//! artifact creature tokens are created instead.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Holo-Engineer
static ILLUSION: CardDef = Token::IllusionTokenC.card();

pub static CARD: CardDef = Printed::HoloEngineer
    .abilities(&[
        when_enters(&create_tokens(you(), &ILLUSION, 1)),
        Ability::replacing(&Replacement::creates_instead(
            Players::You,
            Types::PERMANENT,
            &ILLUSION,
        )),
    ])
    .card()
    .creating(&[&ILLUSION]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Another effect's tokens are Illusions instead")
                .battlefield(P0, &[Card::HoloEngineer, Card::Plains, Card::Plains])
                .hand(P0, &[Card::RaiseTheAlarm])
                .interaction(&[Card::RaiseTheAlarm])
                .actions(&[
                    ME.casts(Card::RaiseTheAlarm),
                    Resolve,
                    ME.controls(Token::IllusionTokenC.name, 2),
                    ME.controls("Soldier Token", 0),
                ]),
        ];
}
