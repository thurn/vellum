// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsoaked Insight {5}{B/R}{B/R}
//! Sorcery
//!
//! This spell costs {1} less to cast for each 1 life your opponents have lost this turn.
//! Target opponent exiles the top three cards of their library. Until the end of your next turn,
//! you may play those cards. If you cast a spell this way, mana of any type can be spent to cast
//! it.
//!
//! Sanguine Morass
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BloodsoakedInsight,
    PrintedShape::BloodsoakedInsight,
    &[
        Printed::BloodsoakedInsight.abilities(&[
            Ability::rule_change(&RuleChange::costs_less_for_each(&Amount::Tally(
                Players::EachOpponent,
                Tally::LifeLost,
                Span::ThisTurn,
            )))
            .on_the_stack(),
            Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    exile(top_of_library(&target_player(), 3)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played().any_mana(),
                    ),
                ])),
        ]),
        Printed::SanguineMorass.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet {
                colors: 0b00_1100,
                amount: 1,
            }),
        ]),
    ],
);
