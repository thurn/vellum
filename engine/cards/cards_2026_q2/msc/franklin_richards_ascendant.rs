// Generated from the card store by `just card header`: notes go below the end marker.
//! Franklin Richards, Ascendant {5}{R}
//! Legendary Creature — Mutant Hero, 6/6
//!
//! At the beginning of combat on your turn, if you've cast a noncreature spell this turn, discover
//! 6. (Exile cards from the top of your library until you exile a nonland card with mana value 6 or
//! less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom
//! in a random order.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(6));

pub static CARD: CardDef = Printed::FranklinRichardsAscendant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::Not(&Filter::Types(Types::CREATURE)),
            ))
            .effect(&DISCOVER),
    ])
    .card();
