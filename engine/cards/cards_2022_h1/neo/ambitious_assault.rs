// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambitious Assault {2}{R}
//! Instant
//!
//! Creatures you control get +2/+0 until end of turn. If you control a modified creature, draw a
//! card. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.

use crate::prelude::*;

const MODIFIED_CREATURES_YOU_CONTROL: Objects =
    permanents(Filter::All(&[creature(), Filter::Modified, yours()]));

pub static CARD: CardDef = Printed::AmbitiousAssault
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(creature_you_control()),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
        if_then(
            Condition::Compare(
                Amount::Count(&MODIFIED_CREATURES_YOU_CONTROL),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &draw(you(), 1),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ambitious Assault pumps your creatures and draws with an equipped creature")
            .hand(P0, &[Card::AmbitiousAssault])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Prop::Equipment,
                    Prop::Vanilla,
                    Prop::Flier,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                ME.casts(Card::AmbitiousAssault),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 2),
                ME.pt(Prop::Flier, 5, 1),
                THEM.pt(Prop::Vanilla, 2, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(Prop::Vanilla, 3, 2),
                ME.pt(Prop::Flier, 3, 1),
            ]),
        Scenario::new("Ambitious Assault draws with a +1/+1 counter and pumps only creatures")
            .hand(P0, &[Card::AmbitiousAssault])
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Prop::Artifact,
                ],
            )
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.casts(Card::AmbitiousAssault),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 2),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new(
            "Ambitious Assault does not draw when only an opponent controls a modified creature",
        )
        .hand(P0, &[Card::AmbitiousAssault])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Prop::Vanilla,
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1)],
        )
        .library(P0, &[Card::Island, Card::Forest])
        .actions(&[
            ME.casts(Card::AmbitiousAssault),
            Resolve,
            ME.pt(Prop::Vanilla, 4, 1),
            THEM.pt(Prop::Vanilla, 3, 2),
            ME.has(Zone::Hand, Card::Island, 0),
        ]),
    ];
}
