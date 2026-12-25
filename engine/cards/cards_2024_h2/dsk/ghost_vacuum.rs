// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Vacuum {1}
//! Artifact
//!
//! {T}: Exile target card from a graveyard.
//! {6}, {T}, Sacrifice this artifact: Put each creature card exiled with this artifact onto the
//! battlefield under your control with a flying counter on it. Each of them is a 1/1 Spirit in
//! addition to its other types. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Put each creature card exiled with this artifact onto the battlefield under your control with
/// a flying counter on it. Each of them is a 1/1 Spirit in addition to its other types."
static SPIRITS: PutOnto = PutOnto {
    objects: matching(&exiled_with_this(), creature()),
    under: Some(Players::You),
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[(CounterKind::Flying, Amount::Fixed(1))],
    changed: &[
        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
        Modification::AddSubtype(Subtype::Spirit),
    ],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::GhostVacuum
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile_linked(target())),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&put_onto_battlefield(&SPIRITS)),
    ])
    .card();
