// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain of the Watch {4}{W}{W}
//! Creature — Human Soldier, 3/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Other Soldier creatures you control get +1/+1 and have vigilance.
//! When this creature enters, create three 1/1 white Soldier creature tokens.
// End of the generated card header.
// Phase draft 734a0877a8dc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Captain of the Watch
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::CaptainOfTheWatch
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Soldier),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        when_enters(&create_tokens(you(), &SOLDIER, 3)),
    ])
    .card()
    .creating(&[&SOLDIER]);
