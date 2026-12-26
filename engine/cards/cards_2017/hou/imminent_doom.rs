// Generated from the card store by `just card header`: notes go below the end marker.
//! Imminent Doom {2}{R}
//! Enchantment
//!
//! This enchantment enters with a doom counter on it.
//! Whenever you cast a spell with mana value equal to the number of doom counters on this
//! enchantment, this enchantment deals that much damage to any target. Then put a doom counter on
//! this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ImminentDoom
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Doom,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Doom)),
            ),
        ))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::ManaValue(Objects::TriggeredOn),
            },
            add_counters(this(), CounterKind::Doom, 1),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
