// Generated from the card store by `just card header`: notes go below the end marker.
//! Eiganjo, Seat of the Empire
//! Legendary Land
//!
//! {T}: Add {W}.
//! Channel — {2}{W}, Discard this card: It deals 4 damage to target attacking or blocking creature.
//! This ability costs {1} less to activate for each legendary creature you control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EiganjoSeatOfTheEmpire
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::channel(mana("{2}{W}"))
            .target(&TargetSpec::permanent(
                vellum_card::phrases::attacking_or_blocking(),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            })
            .costs_less_by(&Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    creature(),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                    Filter::Whose(&Players::You),
                ]),
            })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EIGANJO: &str = Card::EiganjoSeatOfTheEmpire;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Eiganjo taps for white mana")
            .hand(P0, &[EIGANJO, Prop::Artifact])
            .actions(&[
                ME.plays(EIGANJO),
                ME.casts(Prop::Artifact),
                Resolve,
                ME.controls(Prop::Artifact, 1),
                ME.tapped(EIGANJO, 1),
            ]),
        Scenario::new(
            "Channel during the opponent's declare blockers step kills a 4-toughness blocker",
        )
        .interaction(&[Card::AirElemental])
        .hand(P0, &[EIGANJO])
        .battlefield(
            P0,
            &[Prop::Vanilla, Card::Plains, Card::Plains, Card::Plains],
        )
        .battlefield(P1, &[Card::AirElemental])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, Card::AirElemental),
            advance_to(1, TurnStep::DeclareBlockers),
            ME.activates(EIGANJO, 1),
            ME.targets(Card::AirElemental),
            ME.has(Zone::Graveyard, EIGANJO, 1),
            Resolve,
            THEM.has(Zone::Graveyard, Card::AirElemental, 1),
        ]),
        Scenario::new("Channel cannot target a creature that is neither attacking nor blocking")
            .hand(P0, &[EIGANJO])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[ME.can_activate(EIGANJO, false)]),
        Scenario::new("With two legendary creatures, Channel costs one white mana")
            .interaction(&[Card::MagdaBrazenOutlaw, Card::RagavanNimblePilferer])
            .hand(P0, &[EIGANJO])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::MagdaBrazenOutlaw,
                    Card::RagavanNimblePilferer,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::RagavanNimblePilferer),
                ME.done_attacking(),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.activates(EIGANJO, 1),
                ME.tapped(Card::Plains, 1),
                Resolve,
                ME.has(Zone::Graveyard, Card::RagavanNimblePilferer, 1),
            ]),
        Scenario::new("Channel works only from the hand")
            .battlefield(
                P0,
                &[
                    EIGANJO,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::DeclareAttackers),
                ME.can_activate(EIGANJO, false),
            ]),
        Scenario::new("Channel deals 4 damage, leaving a 5-toughness blocker alive")
            .interaction(&[Card::GurmagAngler])
            .hand(P0, &[EIGANJO])
            .battlefield(
                P0,
                &[Prop::Vanilla, Card::Plains, Card::Plains, Card::Plains],
            )
            .battlefield(P1, &[Card::GurmagAngler])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.passes(),
                THEM.chooses(DecisionKind::Blocker, Card::GurmagAngler),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.activates(EIGANJO, 1),
                ME.targets(Card::GurmagAngler),
                Resolve,
                THEM.controls(Card::GurmagAngler, 1),
                THEM.has(Zone::Graveyard, Card::GurmagAngler, 0),
            ]),
    ];
}
