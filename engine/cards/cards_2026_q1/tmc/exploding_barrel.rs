// Generated from the card store by `just card header`: notes go below the end marker.
//! Exploding Barrel {3}
//! Artifact
//!
//! {T}: Add one mana of any color. Put a pressure counter on this artifact.
//! {8}, {T}, Sacrifice this artifact: It deals 20 damage to target creature. This ability costs {1}
//! less to activate for each pressure counter on this artifact. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 4d36fcc04ec0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplodingBarrel
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                add_counters(this(), CounterKind::Pressure, 1),
            ]),
        ),
        Ability::activated(Cost::of(mana("{8}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .costs_less_by(&Amount::Counters(Objects::This, CounterKind::Pressure))
            .as_a_sorcery()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(20),
            }),
    ])
    .card();
