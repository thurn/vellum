// Generated from the card store by `just card header`: notes go below the end marker.
//! Imodane's Recruiter {2}{R}
//! Creature — Human Knight, 2/2
//!
//! When this creature enters, creatures you control get +1/+0 and gain haste until end of turn.
//!
//! Train Troops {4}{W}
//! Sorcery — Adventure
//!
//! Create two 2/2 white Knight creature tokens with vigilance. (Then exile this card. You may cast
//! the creature later from exile.)
// End of the generated card header.
// Phase draft db9485279fbf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Imodane's Recruiter // Train Troops
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = card_with_shape(
    Card::ImodanesRecruiter,
    PrintedShape::ImodanesRecruiter,
    &[
        Printed::ImodanesRecruiter.abilities(&[when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))]),
        Printed::TrainTroops.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &KNIGHT,
            2,
        ))]),
    ],
)
.creating(&[&KNIGHT]);
