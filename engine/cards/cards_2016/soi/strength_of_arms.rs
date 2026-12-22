// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Arms {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. If you control an Equipment, create a 1/1 white
//! Human Soldier creature token.
// End of the generated card header.
// Phase draft 3458f69193c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Strength of Arms
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::StrengthOfArms
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &HUMAN_SOLDIER, 1),
            ),
        ]))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
