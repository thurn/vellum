// Generated from the card store by `just card header`: notes go below the end marker.
//! Champions of the Shoal {3}{U}
//! Creature — Merfolk Soldier, 4/6
//!
//! As an additional cost to cast this spell, behold a Merfolk and exile it. (Exile a Merfolk you
//! control or a Merfolk card from your hand.)
//! Whenever this creature enters or becomes tapped, tap up to one target creature and put a stun
//! counter on it.
//! When this creature leaves the battlefield, return the exiled card to its owner's hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PAIRED_EFFECT_0: Effect = sequence(&[
    Effect::Tap(target()),
    add_counters(target(), CounterKind::Stun, 1),
]);

pub static CARD: CardDef = Printed::ChampionsOfTheShoal
    .additional_cost(&[CostPart::behold_and_exile(&Filter::Subtype(
        Subtype::Merfolk,
    ))])
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature())),
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .effect(&PAIRED_EFFECT_0)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .in_paragraph_before(),
        when_leaves(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHOAL: &str = Card::ChampionsOfTheShoal;
    const MERFOLK: &str = Card::RiverMerfolk;
    const MERFOLK_TOKEN: &str = Token::MerfolkToken.name;
    const MENTOR: &str = Card::SilvergillMentor;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Champions of the Shoal exiles a Merfolk, stuns on entry, and returns it when leaving",
        )
        .interaction(&[MERFOLK, Card::Unsummon])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Card::GrizzlyBears])
        .hand(P0, &[SHOAL, MERFOLK, Card::Unsummon])
        .actions(&[
            ME.casts(SHOAL),
            ME.has(Zone::Exile, MERFOLK, 1),
            Resolve,
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            ME.targets(Card::GrizzlyBears),
            Resolve,
            THEM.tapped(Card::GrizzlyBears, 1),
            THEM.counters(Card::GrizzlyBears, CounterKind::Stun, 1),
            ME.casts(Card::Unsummon),
            ME.targets(SHOAL),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, MERFOLK, 1),
            ME.has(Zone::Hand, SHOAL, 1),
        ]),
        Scenario::new("A Merfolk token exiled for Champions of the Shoal never returns")
            .interaction(&[Card::Unsummon, MERFOLK_TOKEN, MENTOR])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .permanents(
                P0,
                &[
                    Permanent::token(MERFOLK_TOKEN),
                    Permanent::token(MERFOLK_TOKEN),
                ],
            )
            .hand(P0, &[SHOAL, Card::Unsummon])
            .graveyard(P1, &[MENTOR])
            .actions(&[
                ME.casts(SHOAL),
                ME.controls(MERFOLK_TOKEN, 1),
                Resolve,
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 0 }),
                ME.casts(Card::Unsummon),
                ME.targets(SHOAL),
                Resolve,
                Resolve,
                ME.controls(MERFOLK_TOKEN, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new(
            "Champions of the Shoal stuns a target creature when it becomes tapped attacking",
        )
        .battlefield(P0, &[SHOAL])
        .battlefield(P1, &[Card::GrizzlyBears])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHOAL),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            ME.targets(Card::GrizzlyBears),
            Resolve,
            THEM.tapped(Card::GrizzlyBears, 1),
            THEM.counters(Card::GrizzlyBears, CounterKind::Stun, 1),
        ]),
        Scenario::new("An exiled Merfolk owned by an opponent returns to that opponent's hand")
            .interaction(&[MERFOLK, Card::ActOfTreason, Card::Unsummon])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                ],
            )
            .hand(P0, &[SHOAL, Card::ActOfTreason, Card::Unsummon])
            .battlefield(P1, &[MERFOLK])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                Resolve,
                ME.controls(MERFOLK, 1),
                ME.casts(SHOAL),
                THEM.has(Zone::Exile, MERFOLK, 1),
                Resolve,
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 0 }),
                ME.casts(Card::Unsummon),
                Resolve,
                Resolve,
                THEM.has(Zone::Hand, MERFOLK, 1),
                ME.has(Zone::Hand, MERFOLK, 0),
            ]),
    ];
}
