// Generated from the card store by `just card header`: notes go below the end marker.
//! Numa, Joraga Chieftain {2}{G}
//! Legendary Creature — Elf Warrior, 2/2
//!
//! At the beginning of combat on your turn, you may pay {X}{X}. When you do, distribute X +1/+1
//! counters among any number of target Elves.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

static ELVES: TargetSpec =
    TargetSpec::up_to_carried(TargetKind::Permanent, Filter::Subtype(Subtype::Elf));

pub static CARD: CardDef = Printed::NumaJoragaChieftain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may_pay(you(), mana("{X}{X}")),
                reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&ELVES)
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Carried,
                },
            }),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
