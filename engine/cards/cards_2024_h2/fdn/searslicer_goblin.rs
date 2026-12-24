// Generated from the card store by `just card header`: notes go below the end marker.
//! Searslicer Goblin {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! Raid — At the beginning of your end step, if you attacked this turn, create a 1/1 red Goblin
//! creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Searslicer Goblin
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SearslicerGoblin
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::AttackedThisTurn(you()))
            .effect(&create_tokens(you(), &GOBLIN, 1)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card()
    .creating(&[&GOBLIN]);

