// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, the Cutting Glare {B}{B}{G}
//! Legendary Creature — Gorgon Assassin, 4/4
//!
//! Deathtouch
//! When Vraska enters, if you control six or more lands, destroy target permanent an opponent
//! controls. They create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add
//! one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::VraskaTheCuttingGlare
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(6),
        ))
        .target(&TargetSpec::permanent(Filter::Whose(
            &Players::EachOpponent,
        )))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(target()), &TREASURE, 1),
        ]))])
    .card()
    .creating(&[&TREASURE]);
