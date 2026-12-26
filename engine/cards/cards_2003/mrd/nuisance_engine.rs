// Generated from the card store by `just card header`: notes go below the end marker.
//! Nuisance Engine {3}
//! Artifact
//!
//! {2}, {T}: Create a 0/1 colorless Pest artifact creature token.
// End of the generated card header.
// Provisional (unread 5ce8399aacf3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PEST: CardDef = unprinted_token(
    "Pest Token",
    Supertypes::NONE,
    Types::ARTIFACT.union(Types::CREATURE),
    Subtypes::of(&[Subtype::Pest]),
    Colors::NONE,
    Some((0, 1)),
)
.card();

pub static CARD: CardDef = Printed::NuisanceEngine
    .abilities(
        &[
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&create_tokens(
                you(),
                &PEST,
                1,
            )),
        ],
    )
    .card()
    .creating(&[&PEST]);
