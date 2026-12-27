// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Giant's Fury {1}{R}
//! Sorcery
//!
//! Target Giant you control gets +2/+2 and gains trample until end of turn. Whenever it deals
//! combat damage to a player this turn, exile that many cards from the top of your library. Until
//! the end of your next turn, you may play those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::FireGiantsFury
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Giant),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        // "It" is the Giant the spell targeted, and "that many" the damage it dealt.
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::Carried(Filter::Any),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&sequence(&[
            exile(top_of_library_amount(&you(), &Amount::Carried)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The 3/3 Giant deals 5, so five cards are exiled, and the land among them may be played.
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the Giant's combat damage exiles that many cards, which may be played")
            .interaction(&[Card::HillGiant])
            .battlefield(P0, &[Card::HillGiant, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::FireGiantsFury])
            .library(
                P0,
                &[
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(Card::FireGiantsFury),
                Resolve,
                ME.pt(Card::HillGiant, 5, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::HillGiant),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(15),
                ME.has_cards(Zone::Exile, 5),
                ME.has_cards(Zone::Library, 1),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
        // "This turn": the Giant taken on the opponent's turn exiles nothing when it
        // deals combat damage to its owner.
        Scenario::new("Fire Giant's Fury stops watching the Giant at the end of the turn")
            .interaction(&[Card::HillGiant, Card::ActOfTreason])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::HillGiant, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::FireGiantsFury])
            .hand(P1, &[Card::ActOfTreason])
            .actions(&[
                ME.casts(Card::FireGiantsFury),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::ActOfTreason),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Card::HillGiant),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(17),
                ME.has_cards(Zone::Exile, 0),
            ]),
    ];
}
