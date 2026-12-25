// Generated from the card store by `just card header`: notes go below the end marker.
//! Tameshi, Reality Architect {2}{U}
//! Legendary Creature — Moonfolk Wizard, 2/3
//!
//! Whenever one or more noncreature permanents are returned to hand, draw a card. This ability
//! triggers only once each turn.
//! {X}{W}, Return a land you control to its owner's hand: Return target artifact or enchantment
//! card with mana value X or less from your graveyard to the battlefield. Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const NONCREATURE: Filter = Filter::Not(&Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::TameshiRealityArchitect
    .abilities(&[
        Ability::triggered(
            &Trigger::of(TriggerEvent::ReturnedToHand, Subject::A(NONCREATURE)).batched(),
        )
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(
            mana("{X}{W}"),
            &[CostPart::return_to_hand(Filter::All(&[
                Filter::Types(Types::LAND),
                yours(),
            ]))],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                yours(),
                mana_value_at_most_x(),
            ]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TAMESHI: &str = Card::TameshiRealityArchitect;
    const BOUNCE: &str = Card::Boomerang;

    pub const SCENARIOS: &[Scenario] = &[
        // The land returned for the cost triggers the first ability, which goes on the stack above
        // the second. A permanent returned later in the turn draws nothing.
        Scenario::new("Tameshi draws once a turn as noncreature permanents return to hand")
            .interaction(&[BOUNCE, Card::Spellbook])
            .battlefield(
                P0,
                &[
                    TAMESHI,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[BOUNCE])
            .graveyard(P0, &[Card::Spellbook])
            .library(P0, &[Card::Mountain; 3])
            .actions(&[
                ME.activates(TAMESHI, 1),
                ME.x(0),
                ME.picks(Card::Plains),
                Resolve,
                ME.has(Zone::Hand, Card::Mountain, 1),
                Resolve,
                ME.controls(Card::Spellbook, 1),
                ME.casts(BOUNCE),
                ME.targets(Card::Spellbook),
                Resolve,
                ME.has(Zone::Hand, Card::Spellbook, 1),
                stack(0),
                ME.has(Zone::Hand, Card::Mountain, 1),
            ]),
        // "Returned to hand" is said of any permanent, whoever controls it, but of no creature
        // here.
        Scenario::new("Tameshi sees an opponent's land return to hand but no creature")
            .interaction(&[BOUNCE, Card::Unsummon])
            .battlefield(P0, &[TAMESHI, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[Card::Unsummon, BOUNCE])
            .battlefield(P1, &[Card::Swamp, Prop::Vanilla])
            .library(P0, &[Card::Mountain; 3])
            .actions(&[
                ME.casts(Card::Unsummon),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.has(Zone::Hand, Card::Mountain, 0),
                ME.casts(BOUNCE),
                ME.targets(Card::Swamp),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::Mountain, 1),
            ]),
    ];
}
