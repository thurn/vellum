// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrogoyf {3}{R}
//! Creature — Lhurgoyf, */1+*
//!
//! Pyrogoyf's power is equal to the number of card types among cards in all graveyards and its
//! toughness is equal to that number plus 1.
//! Whenever this creature or another Lhurgoyf creature you control enters, that creature deals
//! damage equal to its power to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        creature(),
        Filter::Subtype(Subtype::Lhurgoyf),
        yours(),
    ])),
);

const CARD_TYPES: Amount = Amount::CardTypesAmong(&Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::Pyrogoyf
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CARD_TYPES, &Amount::Plus(1, &CARD_TYPES))],
        }),
        Ability::triggered(&ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&damage_from(
                that_card(),
                &Recipients::target(SpecIx::new(0)),
                Amount::Power(that_card()),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A dying Pyrogoyf deals its last power in damage")
            .interaction(&[Card::Badlands, Card::DoomBlade, Card::Bitterblossom])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                ],
            )
            .hand(P0, &[Card::Pyrogoyf, Card::DoomBlade])
            .graveyard(P0, &[Card::Swamp])
            .library(P0, &[Card::Island; 20])
            .graveyard(P1, &[Card::Bitterblossom])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Pyrogoyf),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::cast(P0, Card::DoomBlade),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Pyrogoyf),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 17,
                }),
            ]),
        Scenario::new("Pyrogoyf triggers again as Cloudshift returns it")
            .interaction(&[Card::Plateau, Card::Cloudshift, Card::Bitterblossom])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                    Card::Plateau,
                ],
            )
            .hand(P0, &[Card::Pyrogoyf, Card::Cloudshift])
            .graveyard(P0, &[Card::Swamp])
            .library(P0, &[Card::Island; 20])
            .graveyard(P1, &[Card::Bitterblossom])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Pyrogoyf),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P0),
                Action::cast(P0, Card::Cloudshift),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::Pyrogoyf,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 13,
                }),
            ]),
    ];
}
