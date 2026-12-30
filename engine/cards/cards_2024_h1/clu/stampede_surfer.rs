// Generated from the card store by `just card header`: notes go below the end marker.
//! Stampede Surfer {3}{R/G}{R/G}
//! Creature — Human Warrior, 4/4
//!
//! Haste
//! Whenever this creature attacks, for each opponent, you create a 2/2 green Boar creature token
//! that's tapped and attacking that opponent.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BOAR: CardDef = Token::BoarToken.card();

pub static CARD: CardDef = Printed::StampedeSurfer
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&for_each_player(
            each_opponent(),
            &create_tokens_arriving(
                you(),
                &BOAR,
                Amount::Fixed(1),
                Arrival::attacking_that_player(),
            ),
        )),
    ])
    .card()
    .creating(&[&BOAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
