// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaust, Eyes of the Glade {R/W}{G}
//! Legendary Creature — Dryad Detective, 2/2
//!
//! Whenever a creature you control that was turned face up this turn deals combat damage to a
//! player, draw a card.
//! {T}: Turn target face-down attacking creature you control face up.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::KaustEyesOfTheGlade
    .abilities(&[
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                creature(),
                yours(),
                Filter::TurnedUpThisTurn,
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::part(&CostPart::TAP))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                yours(),
                Filter::FaceDown,
                Filter::Attacking,
            ])))
            .effect(&turn_face_up(target())),
    ])
    .card();
