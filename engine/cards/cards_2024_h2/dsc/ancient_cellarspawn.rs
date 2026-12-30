// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Cellarspawn {1}{B}{B}
//! Enchantment Creature — Horror, 3/3
//!
//! Each spell you cast that's a Demon, Horror, or Nightmare costs {1} less to cast.
//! Whenever you cast a spell, if the amount of mana spent to cast it was less than its mana value,
//! target opponent loses life equal to the difference.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientCellarspawn
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Demon),
                Filter::Subtype(Subtype::Horror),
                Filter::Subtype(Subtype::Nightmare),
            ]),
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::casts(you(), Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::LessThan,
                Amount::ManaValue(Objects::TriggeredOn),
            ))
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Difference(
                    &Amount::ManaValue(Objects::TriggeredOn),
                    &Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                ),
            }),
    ])
    .card();
