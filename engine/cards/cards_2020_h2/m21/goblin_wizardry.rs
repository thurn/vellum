// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Wizardry {3}{R}
//! Instant
//!
//! Create two 1/1 red Goblin Wizard creature tokens with prowess. (Whenever you cast a noncreature
//! spell, they get +1/+1 until end of turn.)
// End of the generated card header.
// Provisional (unread c1f31b48937d, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Goblin Wizardry
static GOBLIN_WIZARD: CardDef = Token::GoblinWizardToken
    .abilities(&[Ability::prowess()])
    .card();

pub static CARD: CardDef = Printed::GoblinWizardry
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN_WIZARD, 2))])
    .card()
    .creating(&[&GOBLIN_WIZARD]);
