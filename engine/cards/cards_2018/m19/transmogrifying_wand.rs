// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmogrifying Wand {3}
//! Artifact
//!
//! This artifact enters with three charge counters on it.
//! {1}, {T}, Remove a charge counter from this artifact: Destroy target creature. Its controller
//! creates a 2/4 white Ox creature token. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 5f6b9d3158df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Transmogrifying Wand
static OX: CardDef = Token::OxToken.card();

pub static CARD: CardDef = Printed::TransmogrifyingWand
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Charge)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            create_tokens(controller_of(nth_target(0)), &OX, 1),
        ])),
    ])
    .card()
    .creating(&[&OX]);
