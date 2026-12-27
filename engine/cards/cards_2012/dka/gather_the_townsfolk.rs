// Generated from the card store by `just card header`: notes go below the end marker.
//! Gather the Townsfolk {1}{W}
//! Sorcery
//!
//! Create two 1/1 white Human creature tokens.
//! Fateful hour — If you have 5 or less life, create five of those tokens instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Gather the Townsfolk
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::GatherTheTownsfolk
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Life(Players::You),
            Comparison::AtMost,
            Amount::Fixed(5),
        ),
        &create_tokens(you(), &HUMAN, 5),
        &create_tokens(you(), &HUMAN, 2),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Fateful hour")])
    .card()
    .creating(&[&HUMAN]);
