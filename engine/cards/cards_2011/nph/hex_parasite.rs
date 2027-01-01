// Generated from the card store by `just card header`: notes go below the end marker.
//! Hex Parasite {1}
//! Artifact Creature — Phyrexian Insect, 1/1
//!
//! {X}{B/P}: Remove up to X counters from target permanent. For each counter removed this way, this
//! creature gets +1/+0 until end of turn. ({B/P} can be paid with either {B} or 2 life.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexParasite
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{B/P}")))
        .target(&TargetSpec::permanent(Filter::Any))
        .effect(&sequence(&[
            Effect::Counters(CounterEffect::RemoveCounters {
                objects: target(),
                kind: None,
                count: Amount::X,
                up_to: true,
            }),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ThatMany,
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARASITE: &str = Card::HexParasite;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an X above the counter count pumps only for the counters removed")
            .battlefield(
                P0,
                &[PARASITE, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .permanents(
                P1,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 2)],
            )
            .actions(&[
                ME.activates(PARASITE, 0),
                ME.x(3),
                ME.chooses_number(0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.removes_counter(CounterKind::PlusOne),
                ME.removes_counter(CounterKind::PlusOne),
                THEM.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                ME.pt(PARASITE, 3, 1),
            ]),
        Scenario::new("{B/P} is paid with life and one counter of a larger X gives +1/+0")
            .battlefield(P0, &[PARASITE, Card::Swamp, Card::Swamp, Card::Swamp])
            .permanents(
                P1,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1)],
            )
            .actions(&[
                ME.activates(PARASITE, 0),
                ME.x(3),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.removes_counter(CounterKind::PlusOne),
                ME.life(18),
                ME.pt(PARASITE, 2, 1),
            ]),
    ];
}
