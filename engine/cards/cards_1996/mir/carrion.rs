// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion {1}{B}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Create X 0/1 black Insect creature tokens, where X is the sacrificed creature's power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSECT: CardDef = unprinted_token(
    "Insect Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Insect]),
    Colors::BLACK,
    Some((0, 1)),
)
.card();

pub static CARD: CardDef = Printed::Carrion
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &INSECT,
        Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&INSECT]);
