// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashiok, Sculptor of Fears {4}{U}{B}
//! Legendary Planeswalker — Ashiok, loyalty 4
//!
//! +2: Draw a card. Each player mills two cards.
//! −5: Put target creature card from a graveyard onto the battlefield under your control.
//! −11: Gain control of all creatures target opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::AshiokSculptorOfFears
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .effect(&sequence(&[draw(you(), 1), mill(each_player(), 2)])),
        Ability::activated(Cost::loyalty(-5))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
        Ability::activated(Cost::loyalty(-11))
            .target(&TargetSpec::opponent())
            .effect(&modify(
                permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();
