// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuldotha Rebirth {R}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact.
//! Create three 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kuldotha Rebirth
static GOBLIN: CardDef = Token::GoblinToken.card();
pub static CARD: CardDef = Printed::KuldothaRebirth
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))])
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 3))])
    .card()
    .creating(&[&GOBLIN]);
