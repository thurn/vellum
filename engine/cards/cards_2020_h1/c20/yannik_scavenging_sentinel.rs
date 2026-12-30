// Generated from the card store by `just card header`: notes go below the end marker.
//! Yannik, Scavenging Sentinel {2}{G}{W}
//! Legendary Creature — Hyena Beast, 3/3
//!
//! Partner with Nikara, Lair Scavenger
//! Vigilance
//! When Yannik enters, exile another creature you control until Yannik leaves the battlefield. When
//! you do, distribute X +1/+1 counters among any number of target creatures, where X is the exiled
//! creature's power.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{DividedTotal, SpecIx};

const CHOSEN: Objects = those();
static YOUR_CREATURES: Objects = permanents(creature_you_control());

// The creature is chosen, not targeted. X is its power as it last existed on the battlefield.
// With Yannik gone nothing is exiled, so nothing triggers.
static EXILE_ANOTHER: Effect = sequence(&[
    choose(
        you(),
        Objects::Other(&YOUR_CREATURES),
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile_until_this_leaves(CHOSEN),
    reflexive_carrying(
        Condition::Did,
        3,
        &Amount::PowerExiledMatching(&Filter::Types(Types::CREATURE)),
    ),
]);

pub static CARD: CardDef = Printed::YannikScavengingSentinel
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Nikara, Lair Scavenger")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Nikara, Lair Scavenger"),
        )),
        when_enters(&EXILE_ANOTHER),
        Ability::triggered(&Trigger::REFLEXIVE)
            .where_x()
            .target(&TargetSpec::creature().range(0, u8::MAX))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Divided {
                    spec: SpecIx::new(0),
                    total: DividedTotal::Of(&Amount::Carried),
                },
            }),
    ])
    .card();
