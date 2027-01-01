// Generated from the card store by `just card header`: notes go below the end marker.
//! Bartz and Boko {3}{G}{G}
//! Legendary Creature — Human Bird, 4/3
//!
//! Affinity for Birds (This spell costs {1} less to cast for each Bird you control.)
//! When Bartz and Boko enters, each other Bird you control deals damage equal to its power to
//! target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AFFINITY_FOR_BIRDS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Bird),
        yours(),
    ]))));

pub static CARD: CardDef = Printed::BartzAndBoko
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_BIRDS),
        when_enters(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Bird),
                yours(),
            ]))),
            to: &Recipients::Permanents(target()),
            amount: Amount::Power(Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Bird),
                yours(),
            ])))),
        }))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ]))),
    ])
    .card();
