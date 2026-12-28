// Generated from the card store by `just card header`: notes go below the end marker.
//! Rules of Acquisition {3}{U}{U}
//! Sorcery
//!
//! Choose one —
//! • Follow the 3rd Rule — Gain control of target nonland permanent an opponent controls. That
//! opponent draws three cards.
//! • Follow the 98th Rule — Target opponent gains control of target nonland permanent you control.
//! If they do, you draw three cards.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RulesOfAcquisition
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &for_each_player(
                its_controller(),
                &sequence(&[
                    modify(target(), &[Modification::Control], Duration::Indefinite),
                    draw(that_player(), 3),
                ]),
            ),
            &[TargetSpec::permanent(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::EachOpponent),
            ]))],
        )
        .costed(ManaCost::NONE, Some("Follow the 3rd Rule")),
        Mode::new(
            &sequence(&[
                modify(
                    nth_target(1),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                ),
                if_then(Condition::Did, &draw(you(), 3)),
            ]),
            &[
                TargetSpec::opponent(),
                TargetSpec::permanent(Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ])),
            ],
        )
        .costed(ManaCost::NONE, Some("Follow the 98th Rule")),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::RulesOfAcquisition;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("the opponent who lost the permanent draws three cards")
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
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SELF])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4])
        .actions(&[
            ME.casts(SELF),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has_cards(Zone::Hand, 3),
            ME.has_cards(Zone::Hand, 0),
        ])];
}
