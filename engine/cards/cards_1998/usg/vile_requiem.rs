// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Requiem {2}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! {1}{B}, Sacrifice this enchantment: Destroy up to X target nonblack creatures, where X is the
//! number of verse counters on this enchantment. They can't be regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VERSES: Amount = Amount::Counters(Objects::This, CounterKind::Verse);

pub static CARD: CardDef = Printed::VileRequiem
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::up_to_amount(
                &VERSES,
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&Filter::Colors(Colors::BLACK))]),
            ))
            .effect(&destroy_without_regeneration(target())),
    ])
    .card();
