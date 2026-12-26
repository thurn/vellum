// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazuul's Fury {2}{R}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Kazuul's Fury deals damage equal to the sacrificed creature's power to any target.
//!
//! Kazuul's Cliffs
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{CostAction, SpecIx};

pub static CARD: CardDef = card_with_shape(
    Card::KazuulsFury,
    PrintedShape::KazuulsFury,
    &[
        Printed::KazuulsFury
            .additional_cost(&[CostPart::sacrifice(creature())])
            .abilities(&[Ability::spell().target(&TargetSpec::any_target()).effect(
                &Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
                },
            )]),
        Printed::KazuulsCliffs.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
