// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Schemer {4}{B}
//! Sorcery
//!
//! Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield
//! under your control. It's an artifact in addition to its other types.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "Planeswalk" moves no card: no format has a planar deck.
const WILL: Effect = Effect::vote(
    &["planeswalk", "chaos"],
    &if_else(
        Condition::Compare(Amount::Votes(0), Comparison::MoreThan, Amount::Votes(1)),
        &Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
        &Effect::Keyword(&KeywordEffect::ChaosEnsues),
    ),
);

pub static CARD: CardDef = Printed::PathOfTheSchemer
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(each_player(), 2),
        choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::CREATURE),
            ),
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_onto_battlefield(&PutOnto {
            changed: &[Modification::AddTypes(Types::ARTIFACT)],
            ..onto_battlefield_under(those(), you())
        }),
        WILL,
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an opponent's milled creature returns under your control")
                .battlefield(P0, &[Card::Swamp; 5])
                .hand(P0, &[Card::PathOfTheSchemer])
                .library(P0, &[Card::Island; 2])
                .library(
                    P1,
                    &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
                )
                .actions(&[
                    ME.casts(Card::PathOfTheSchemer),
                    Resolve,
                    ME.chooses_number(1),
                    THEM.chooses_number(1),
                    ME.controls(Prop::Vanilla, 1),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 0),
                ]),
        ];
}
