// Generated from the card store by `just card header`: notes go below the end marker.
//! What Must Be Done {3}{W}{W}
//! Sorcery
//!
//! Choose one —
//! • Let the World Burn — Destroy all artifacts and creatures.
//! • Release Juno — Return target historic permanent card from your graveyard to the battlefield.
//! It enters with two additional +1/+1 counters on it if it's a creature. (Artifacts, legendaries,
//! and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return it to the battlefield. It enters with two additional +1/+1 counters on it if it's a
/// creature."
static RETURNED: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
    changed: &[],
    attacking_if: None,
    counters_if: Some(Types::CREATURE),
};

pub static CARD: CardDef = Printed::WhatMustBeDone
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(permanents(Filter::Types(
                Types::ARTIFACT.union(Types::CREATURE),
            ))),
            &[],
        )
        .costed(ManaCost::NONE, Some("Let the World Burn")),
        Mode::new(
            &put_onto_battlefield(&RETURNED),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Historic,
                yours(),
            ]))],
        )
        .costed(ManaCost::NONE, Some("Release Juno")),
    ]))])
    .card();
