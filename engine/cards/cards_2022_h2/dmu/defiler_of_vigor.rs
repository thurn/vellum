// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiler of Vigor {3}{G}{G}
//! Creature — Phyrexian Wurm, 6/6
//!
//! Trample
//! As an additional cost to cast green permanent spells, you may pay 2 life. Those spells cost {G}
//! less to cast if you paid life this way. This effect reduces only the amount of green mana you
//! pay.
//! Whenever you cast a green permanent spell, put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREEN_PERMANENT: Filter = Filter::All(&[
    Filter::Colors(Colors::GREEN),
    Filter::Types(Types::PERMANENT),
]);

pub static CARD: CardDef =
    Printed::DefilerOfVigor
        .keywords(Keywords::TRAMPLE)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::LifeForLess {
                    spells: GREEN_PERMANENT,
                    color: ManaColor::Green,
                },
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::casts(Players::You, GREEN_PERMANENT)).effect(
                &add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
            ),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Life is paid for each Defiler, though the spell has one {G} to take off.
        Scenario::new("two Defilers of Vigor each take 2 life for Grizzly Bears")
            .battlefield(
                P0,
                &[Card::DefilerOfVigor, Card::DefilerOfVigor, Card::Forest],
            )
            .hand(P0, &[Card::GrizzlyBears])
            .actions(&[
                ME.casts(Card::GrizzlyBears),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.life(16),
                ME.tapped(Card::Forest, 1),
            ]),
    ];
}
