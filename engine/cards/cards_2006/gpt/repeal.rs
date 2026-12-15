// Generated from the card store by `just card header`: notes go below the end marker.
//! Repeal {X}{U}
//! Instant
//!
//! Return target nonland permanent with mana value X to its owner's hand.
//! Draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Repeal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[nonland(), mana_value_is_x()]),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REPEAL: &str = Card::Repeal;
    const SPAWN: &str = "Eldrazi Spawn Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Repeal for X = 2 returns a two-mana creature and draws")
            .hand(P0, &[REPEAL, Card::Plains])
            .battlefield(P0, &[Card::Island; 3])
            .battlefield(P1, &[Prop::Vanilla, Prop::Equipment])
            .actions(&[
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: REPEAL,
                    available: true,
                }),
                ME.casts(REPEAL),
                ME.x(2),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Repeal for X = 0 returns an Eldrazi Spawn token")
            .interaction(&[Card::NestInvader])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[REPEAL])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P1, &[Card::NestInvader])
            .battlefield(P1, &[Card::Forest; 2])
            .actions(&[
                THEM.casts(Card::NestInvader),
                Resolve,
                Resolve,
                THEM.token_pt(SPAWN, 0, 1),
                THEM.passes(),
                ME.casts(REPEAL),
                ME.x(0),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.controls(SPAWN, 0),
                THEM.controls(Card::NestInvader, 1),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Repeal uses the mana cost of the creature a token copied")
            .interaction(&[Card::KikiJikiMirrorBreaker])
            .hand(P0, &[REPEAL, REPEAL])
            .battlefield(P0, &[Card::Island; 6])
            .permanents(
                P0,
                &[
                    Permanent::new(Card::KikiJikiMirrorBreaker),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(Prop::ColorlessCreature),
                ],
            )
            .library(P0, &[Card::Island; 2])
            .actions(&[
                ME.activates(Card::KikiJikiMirrorBreaker, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 2),
                ME.casts(REPEAL),
                ME.x(2),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(REPEAL),
                ME.x(2),
                Resolve,
                ME.controls(Prop::Vanilla, 0),
                ME.controls(Prop::ColorlessCreature, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
            ]),
        Scenario::new("Repeal for X = 0 returns an Endless One cast for four")
            .interaction(&[Card::EndlessOne])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[REPEAL])
            .battlefield(P0, &[Card::Island; 2])
            .hand(P1, &[Card::EndlessOne])
            .battlefield(
                P1,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Equipment,
                ],
            )
            .actions(&[
                THEM.casts(Card::EndlessOne),
                THEM.x(4),
                Resolve,
                THEM.counters(Card::EndlessOne, CounterKind::PlusOne, 4),
                THEM.passes(),
                ME.casts(REPEAL),
                ME.x(0),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.has(Zone::Hand, Card::EndlessOne, 1),
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Repeal draws no card if its target leaves in response")
            .hand(P0, &[REPEAL])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::ColorlessCreature,
                ],
            )
            .hand(P1, &[Prop::Removal])
            .battlefield(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(REPEAL),
                ME.x(2),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.has(Zone::Graveyard, REPEAL, 1),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Island, 0),
            ]),
    ];
}
