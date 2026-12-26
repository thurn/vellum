// Generated from the card store by `just card header`: notes go below the end marker.
//! Tend the Pests {B}{G}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Create X 1/1 black and green Pest creature tokens with "When this token dies, you gain 1 life,"
//! where X is the sacrificed creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::TendThePests
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &PEST,
        Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&PEST]);
