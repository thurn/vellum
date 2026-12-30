// Generated from the card store by `just card header`: notes go below the end marker.
//! Squee's Revenge {1}{U}{R}
//! Sorcery
//!
//! Choose a number. Flip a coin that many times or until you lose a flip, whichever comes first. If
//! you win all the flips, draw two cards for each flip.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_PER_FLIP: Amount = Amount::Times(2, &Amount::ChosenNumber);

pub static CARD: CardDef = Printed::SqueesRevenge
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseValue {
            player: Players::You,
            kind: ChosenKind::ANY_NUMBER,
            among: None,
        },
        // The first pass follows the choice, and each later one the flip before it, so no coin
        // is flipped after a lost flip. The repeat's total is the flips won.
        Effect::Repeat {
            player: you(),
            body: &if_then(Condition::Did, &flip_coin(you())),
            stop: Stop::Times(&Amount::ChosenNumber),
        },
        if_then(
            Condition::Compare(Amount::ThatMany, Comparison::Equal, Amount::ChosenNumber),
            &Effect::Draw {
                player: you(),
                count: TWO_PER_FLIP,
            },
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::SqueesRevenge;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Choosing zero flips no coin and draws no card")
                .battlefield(P0, &[Card::Island, Card::Mountain, Card::Mountain])
                .hand(P0, &[SPELL])
                .library(P0, &[Card::Island; 3])
                .actions(&[
                    ME.casts(SPELL),
                    Resolve,
                    ME.chooses_number(0),
                    ME.has_cards(Zone::Hand, 0),
                    ME.has_cards(Zone::Library, 3),
                ]),
        ];
}
