// Generated from the card store by `just card header`: notes go below the end marker.
//! Shuri's Fabricator {4}
//! Artifact
//!
//! When this artifact enters, create two tapped Vibranium tokens. (They're artifacts with
//! indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
//! {6}, {T}: Return target artifact card from your graveyard to the battlefield with a finality
//! counter on it. Activate only as a sorcery. (If a permanent with a finality counter on it would
//! be put into a graveyard, exile it instead.)
// End of the generated card header.
// Provisional (unread 5ad23f040ecd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::VIBRANIUM;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ShurisFabricator
    .abilities(&[
        when_enters(&create_tapped_tokens(you(), &VIBRANIUM, 2)),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card()
    .creating(&[&VIBRANIUM]);
