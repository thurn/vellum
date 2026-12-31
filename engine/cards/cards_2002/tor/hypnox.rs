// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypnox {8}{B}{B}{B}
//! Creature — Nightmare Horror, 8/8
//!
//! Flying
//! When this creature enters, if you cast it from your hand, exile all cards from target opponent's
//! hand.
//! When this creature leaves the battlefield, return the exiled cards to their owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Hypnox
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
            .target(&TargetSpec::opponent())
            .effect(&exile_linked(hand_of(&target_player()))),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_hand(exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hypnox sacrificed to Bloodthrone Vampire returns the exiled hand")
                .interaction(&[Card::BloodthroneVampire, Card::Shock])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::BloodthroneVampire,
                    ],
                )
                .hand(P0, &[Card::Hypnox])
                .library(P0, &[Card::Island; 20])
                .hand(P1, &[Card::Shock, "Watchwolf"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::Hypnox),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::Hypnox,
                        token: false,
                        power: 8,
                        toughness: 8,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::Shock),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::Shock),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some("Watchwolf"),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some("Watchwolf"),
                        count: 1,
                    }),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::pass(P0),
                    Action::activate(P0, Card::BloodthroneVampire, 0),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Hypnox),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Hypnox),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some(Card::Shock),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Hand,
                        card: Some("Watchwolf"),
                        count: 1,
                    }),
                ]),
        ];
}
