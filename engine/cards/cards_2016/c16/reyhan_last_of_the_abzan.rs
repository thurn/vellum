// Generated from the card store by `just card header`: notes go below the end marker.
//! Reyhan, Last of the Abzan {1}{B}{G}
//! Legendary Creature — Human Warrior, 0/0
//!
//! Reyhan enters with three +1/+1 counters on it.
//! Whenever a creature you control dies or is put into the command zone, if it had one or more
//! +1/+1 counters on it, you may put that many +1/+1 counters on target creature.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ReyhanLastOfTheAbzan
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::DiesOrPutIntoCommandZone,
            Subject::A(creature_you_control()),
        ))
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            with_counter(CounterKind::PlusOne),
        ))
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Counters(Objects::TriggeredOn, CounterKind::PlusOne),
            },
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Reyhan dies to Lightning Bolt and hands its three counters on.
        Scenario::new("a creature that dies with counters hands that many on")
            .interaction(&[Card::LightningBolt])
            .permanents(
                P0,
                &[Permanent::new(Card::ReyhanLastOfTheAbzan).counters(CounterKind::PlusOne, 3)],
            )
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets(Card::ReyhanLastOfTheAbzan),
                Resolve,
                Resolve,
                ME.yes(),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("a commander that dies hands its counters on once")
            .interaction(&[Card::LightningBolt])
            .format(GameFormat::Commander)
            .commander(P0, Card::ReyhanLastOfTheAbzan)
            .command_zone(P1, &[Prop::ColorlessCreature])
            .permanents(
                P0,
                &[Permanent::new(Card::ReyhanLastOfTheAbzan).counters(CounterKind::PlusOne, 3)],
            )
            .battlefield(P0, &[Prop::GreenCreature])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.targets(Card::ReyhanLastOfTheAbzan),
                Resolve,
                ME.yes(),
                Resolve,
                ME.yes(),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 3),
            ]),
    ];
}
