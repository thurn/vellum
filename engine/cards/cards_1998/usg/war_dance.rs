// Generated from the card store by `just card header`: notes go below the end marker.
//! War Dance {G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! Sacrifice this enchantment: Target creature gets +X/+X until end of turn, where X is the number
//! of verse counters on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarDance
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Verse),
                    &Amount::Counters(Objects::This, CounterKind::Verse),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DANCE: &str = Card::WarDance;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("War Dance adds a verse at upkeep and gives a creature +2/+2")
            .at(1, P1, TurnStep::PostcombatMain)
            .permanents(P0, &[Permanent::new(DANCE).counters(CounterKind::Verse, 1)])
            .battlefield(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.counters(DANCE, CounterKind::Verse, 2),
                ME.activates(DANCE, 1),
                ME.targets(Prop::Vanilla),
                ME.has(Zone::Graveyard, DANCE, 1),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 3),
            ]),
        Scenario::new("War Dance with no verses still targets a creature")
            .at(1, P1, TurnStep::PostcombatMain)
            .battlefield(P0, &[DANCE, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.counters(DANCE, CounterKind::Verse, 0),
                ME.activates(DANCE, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
