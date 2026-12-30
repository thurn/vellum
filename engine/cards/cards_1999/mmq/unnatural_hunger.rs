// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnatural Hunger {3}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the upkeep of enchanted creature's controller, this Aura deals damage equal
//! to that creature's power to that player unless they sacrifice another creature of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnaturalHunger
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&Effect::Choice(ChoiceEffect::UnlessSacrifices {
            player: Players::ThatPlayer,
            count: Amount::Fixed(1),
            // "Another" is other than the enchanted creature, not other than this Aura.
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
            ]),
            otherwise: &Effect::DealDamage {
                to: Recipients::Players(Players::ThatPlayer),
                amount: Amount::Power(Objects::AttachedTo),
            },
        })),
    ])
    .card();
