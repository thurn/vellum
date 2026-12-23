// Generated from the card store by `just card header`: notes go below the end marker.
//! Azula, On the Hunt {3}{B}
//! Legendary Creature — Human Noble, 4/3
//!
//! Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
//! Whenever Azula attacks, you lose 1 life and create a Clue token. (It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::AzulaOnTheHunt
    .abilities(&[
        firebending(2),
        whenever_attacks(&sequence(&[
            lose_life(you(), 1),
            create_tokens(you(), &CLUE, 1),
        ])),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AZULA: &str = Card::AzulaOnTheHunt;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("attacking costs a life and makes a Clue")
        .battlefield(P0, &[AZULA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AZULA),
            ME.chooses(DecisionKind::TriggerOrder, AZULA),
            Resolve,
            Resolve,
            ME.life(19),
            THEM.life(20),
            ME.controls("Clue Token", 1),
        ])];
}
