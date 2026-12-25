// Generated from the card store by `just card header`: notes go below the end marker.
//! Titan Forge {3}
//! Artifact
//!
//! {3}, {T}: Put a charge counter on this artifact.
//! {T}, Remove three charge counters from this artifact: Create a 9/9 colorless Golem artifact
//! creature token.
// End of the generated card header.
// Provisional (unread 696bfb18c152, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Titan Forge
static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = Printed::TitanForge
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove_n(CounterKind::Charge, 3),
        ]))
        .effect(&create_tokens(you(), &GOLEM, 1)),
    ])
    .card()
    .creating(&[&GOLEM]);
