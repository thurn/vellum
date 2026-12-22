// Generated from the card store by `just card header`: notes go below the end marker.
//! Consume Strength {1}{B}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. Another target creature gets -2/-2 until end of
//! turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumeStrength
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            modify(
                nth_target(1),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Consume Strength gives +2/+2 to one creature and -2/-2 to another")
            .hand(P0, &[Card::ConsumeStrength])
            .battlefield(P0, &[Card::Swamp, Card::Forest, Card::Forest])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).tapped()])
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .library(P0, &[Card::Swamp, Card::Swamp])
            .library(P1, &[Card::Swamp, Card::Swamp])
            .actions(&[
                ME.casts(Card::ConsumeStrength),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.pt(Prop::Vanilla, 4, 3),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                advance_to(2, TurnStep::PrecombatMain),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Consume Strength cannot be cast with only one creature on the battlefield")
            .hand(P0, &[Card::ConsumeStrength, Prop::Artifact])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                    Card::Plains,
                    Prop::Vanilla,
                ],
            )
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new(
            "Consume Strength still gives -2/-2 when the first target leaves in response",
        )
        .hand(P0, &[Card::ConsumeStrength])
        .battlefield(
            P0,
            &[Card::Swamp, Card::Forest, Card::Forest, Prop::Vanilla],
        )
        .hand(P1, &[Prop::Removal])
        .battlefield(
            P1,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Prop::GreenWhiteCreature,
            ],
        )
        .library(P0, &[Card::Swamp, Card::Swamp])
        .library(P1, &[Card::Swamp, Card::Swamp])
        .actions(&[
            ME.casts(Card::ConsumeStrength),
            ME.targets(Prop::Vanilla),
            THEM.casts(Prop::Removal),
            THEM.targets(Prop::Vanilla),
            Resolve,
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            THEM.pt(Prop::GreenWhiteCreature, 1, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.pt(Prop::GreenWhiteCreature, 3, 3),
        ]),
        Scenario::new(
            "Consume Strength cannot be cast when the only second creature is taxed past available mana",
        )
        .interaction(&[Card::IcefallRegent])
        .hand(P0, &[Card::ConsumeStrength, Prop::Artifact])
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Forest,
                Card::Forest,
                Card::Plains,
                Prop::Vanilla,
            ],
        )
        .battlefield(P1, &[Card::IcefallRegent])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new(
            "Consume Strength skips taxed creature when only two free creatures are affordable",
        )
        .interaction(&[Card::IcefallRegent])
        .hand(P0, &[Card::ConsumeStrength])
        .battlefield(
            P0,
            &[
                Card::Swamp,
                Card::Forest,
                Card::Forest,
                Prop::Vanilla,
                Prop::GreenCreature,
            ],
        )
        .battlefield(P1, &[Card::IcefallRegent])
        .library(P0, &[Card::Swamp, Card::Swamp])
        .library(P1, &[Card::Swamp, Card::Swamp])
        .actions(&[
            ME.casts(Card::ConsumeStrength),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.pt(Prop::Vanilla, 4, 3),
            ME.controls(Prop::GreenCreature, 0),
            ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
        ]),
    ];
}
