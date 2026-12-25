// Generated from the card store by `just card header`: notes go below the end marker.
//! Phoenix Down {W}
//! Artifact
//!
//! {1}{W}, {T}, Exile this artifact: Choose one —
//! • Return target creature card with mana value 4 or less from your graveyard to the battlefield
//! tapped.
//! • Exile target Skeleton, Spirit, or Zombie.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhoenixDown
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{1}{W}"), &[CostPart::TAP, CostPart::EXILE]),
        &Modal::choose_one(&[
            Mode::new(
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: true,
                    linked: false,
                    attacking: None,
                    attacking_if: None,
                    counters_if: None,
                    counters: &[],
                    changed: &[],
                }),
                &[TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    mana_value_at_most(4),
                    yours(),
                ]))],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Skeleton),
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Subtype(Subtype::Zombie),
                ]))],
            ),
        ]),
    )])
    .card();
