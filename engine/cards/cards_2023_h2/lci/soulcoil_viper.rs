// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulcoil Viper {2}{B}
//! Creature — Snake, 2/3
//!
//! {B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield with a finality counter on it. Activate only as a sorcery. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (unread 3703fbc43d8c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SoulcoilViper
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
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
    .card();
