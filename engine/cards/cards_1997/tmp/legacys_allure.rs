// Generated from the card store by `just card header`: notes go below the end marker.
//! Legacy's Allure {U}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a treasure counter on this enchantment.
//! Sacrifice this enchantment: Gain control of target creature with power less than or equal to the
//! number of treasure counters on this enchantment. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 15fd3cff780c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegacysAllure
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Treasure, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(
                        Stat::Power,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Treasure)),
                    ),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();
