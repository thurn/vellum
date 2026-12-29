// Generated from the card store by `just card header`: notes go below the end marker.
//! Pest Rescuer {2}{G}
//! Creature — Dryad Druid, 2/2
//!
//! At the beginning of each upkeep, if you don't control a Pest creature token, create a 1/1 black
//! and green Pest creature token with "When this token dies, you gain 1 life."
//! If you would gain life, you gain that much life plus 1 instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pest Rescuer
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::PestRescuer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Pest),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Token,
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&create_tokens(you(), &PEST, 1)),
        Ability::replacing(&Replacement::plus_life_gained(Players::You, 1)),
    ])
    .card()
    .creating(&[&PEST]);
