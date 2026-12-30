// Generated from the card store by `just card header`: notes go below the end marker.
//! Boxing Ring {1}{G}
//! Artifact
//!
//! Whenever a creature you control enters, it fights up to one target creature you don't control
//! with the same mana value.
//! {T}: Create a Treasure token. Activate only if you control a creature that fought this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::BoxingRing
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(creature_you_control()),
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
                ),
            ]),
        ))
        .effect(&fight(that_card(), target())),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::FoughtThisTurn(permanents(
                creature_you_control(),
            )))
            .effect(&create_tokens(you(), &TREASURE, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Boxing Ring".
    const RING: &str = Card::BoxingRing;
    const TREASURE: &str = "Treasure Token";
    /// A creature of each player with power 0 and mana value 0.
    const THOPTER: &str = Prop::ColorlessCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Neither creature deals damage, and both fought all the same.
        Scenario::new("Boxing Ring counts a fight between creatures with power 0")
            .battlefield(P0, &[RING])
            .battlefield(P1, &[THOPTER, Prop::Vanilla])
            .hand(P0, &[THOPTER])
            .actions(&[
                ME.can_activate(RING, false),
                ME.casts(THOPTER),
                Resolve,
                ME.target_count(1),
                ME.activates(RING, 1),
                Resolve,
                ME.controls(TREASURE, 1),
                // The next turns have seen no fight.
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.can_activate(RING, false),
            ]),
        Scenario::new("Boxing Ring fights no creature with another mana value")
            .battlefield(P0, &[RING])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[THOPTER])
            .actions(&[
                ME.casts(THOPTER),
                Resolve,
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.can_activate(RING, false),
            ]),
        // The creature that returns is a new object, which has not fought.
        Scenario::new("Boxing Ring forgets the fight of a creature that left and returned")
            .interaction(&[Card::Cloudshift])
            .battlefield(P0, &[RING, Card::Plains])
            .battlefield(P1, &[THOPTER])
            .hand(P0, &[THOPTER, Card::Cloudshift])
            .actions(&[
                ME.casts(THOPTER),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.can_activate(RING, true),
                ME.casts(Card::Cloudshift),
                Resolve,
                ME.target_count(0),
                Resolve,
                ME.controls(THOPTER, 1),
                ME.can_activate(RING, false),
            ]),
        Scenario::new("Boxing Ring makes no Treasure for a creature that died in its fight")
            .battlefield(P0, &[RING, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Prop::Vanilla, Card::Island])
            .actions(&[
                ME.casts(Prop::Vanilla),
                Resolve,
                ME.target_count(1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.can_activate(RING, false),
            ]),
        Scenario::new("Boxing Ring counts a fight from before it entered")
            .interaction(&[Card::PreyUpon])
            .battlefield(P0, &[THOPTER, Card::Forest, Card::Forest, Card::Forest])
            .battlefield(P1, &[THOPTER])
            .hand(P0, &[RING, Card::PreyUpon])
            .actions(&[
                ME.casts(Card::PreyUpon),
                Resolve,
                ME.casts(RING),
                Resolve,
                ME.activates(RING, 1),
                Resolve,
                ME.controls(TREASURE, 1),
            ]),
        // The turn goes on without its active player, and creatures still fight in it.
        Scenario::new("Boxing Ring counts a fight in the turn of a player who has left the game")
            .interaction(&[Card::Pounce])
            .seats(3)
            .battlefield(P1, &[RING, THOPTER, Card::Forest, Card::Forest])
            .battlefield(P2, &[THOPTER])
            .hand(P1, &[Card::Pounce])
            .actions(&[
                Action::Concede { player: P0 },
                THEM.casts(Card::Pounce),
                THEM.activates(RING, 1),
                THEM.controls(TREASURE, 1),
            ]),
    ];
}
