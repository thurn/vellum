// Generated from the card store by `just card header`: notes go below the end marker.
//! Shepherd of Heroes {4}{W}
//! Creature — Angel Cleric, 3/4
//!
//! Flying
//! When this creature enters, you gain 2 life for each creature in your party. (Your party consists
//! of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShepherdOfHeroes
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(2, &Amount::Party(Players::You)),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHEPHERD: &str = Card::ShepherdOfHeroes;
    const ROGUE: &str = Card::TritonShorethief;

    pub const SCENARIOS: &[Scenario] = &[
        // The Shepherd is a Cleric itself, so with a Rogue the party has two members.
        Scenario::new("Shepherd of Heroes gains four life with two party members")
            .interaction(&[ROGUE])
            .hand(P0, &[SHEPHERD])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    ROGUE,
                ],
            )
            .actions(&[ME.casts(SHEPHERD), Resolve, Resolve, ME.life(24)]),
    ];
}
