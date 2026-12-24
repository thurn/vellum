// Generated from the card store by `just card header`: notes go below the end marker.
//! Patchwork Beastie {G}
//! Artifact Creature — Beast, 3/3
//!
//! Delirium — This creature can't attack or block unless there are four or more card types among
//! cards in your graveyard.
//! At the beginning of your upkeep, you may mill a card. (You may put the top card of your library
//! into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::PatchworkBeastie
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackOrBlock(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&DELIRIUM)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &mill(you(), 1))),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
