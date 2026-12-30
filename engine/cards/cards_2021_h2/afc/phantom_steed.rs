// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Steed {3}{U}
//! Creature — Horse Illusion, 4/3
//!
//! Flash
//! When this creature enters, exile another target creature you control until this creature leaves
//! the battlefield.
//! Whenever this creature attacks, create a tapped and attacking token that's a copy of the exiled
//! card, except it's an Illusion in addition to its other types. Sacrifice that token at end of
//! combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomSteed
    .keywords(Keywords::FLASH)
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Illusion)])])
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&exile_until_this_leaves(target())),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            create_copies_arriving(
                you(),
                Objects::ExiledWithThis,
                Amount::Fixed(1),
                Some(ExceptIx::new(0)),
                &Arrival::attacking(each_opponent()),
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STEED: &str = Card::PhantomSteed;
    const BEAR: &str = Prop::Vanilla;
    const ISLANDS: &[&str] = &[
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Island,
        BEAR,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Phantom Steed attacks beside a copy of the card it exiled")
            .hand(P0, &[STEED])
            .battlefield(P0, ISLANDS)
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(STEED),
                Resolve,
                Resolve,
                ME.controls(BEAR, 0),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(STEED),
                Resolve,
                ME.controls(BEAR, 1),
                ME.attacking(BEAR, 1),
                advance_to(3, TurnStep::PostcombatMain),
                ME.controls(BEAR, 0),
                ME.has(Zone::Exile, BEAR, 1),
            ]),
        Scenario::new("Phantom Steed exiles nothing once it has left the battlefield")
            .interaction(&[Card::Murder])
            .hand(P0, &[STEED, Card::Murder])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    BEAR,
                ],
            )
            .actions(&[
                ME.casts(STEED),
                Resolve,
                ME.casts(Card::Murder),
                ME.targets(STEED),
                Resolve,
                Resolve,
                ME.controls(BEAR, 1),
            ]),
    ];
}
