// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudgoat Ranger {3}{W}{W}
//! Creature — Giant Warrior Ranger, 3/3
//!
//! When this creature enters, create three 1/1 white Kithkin Soldier creature tokens.
//! Tap three untapped Kithkin you control: This creature gets +2/+0 and gains flying until end of
//! turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cloudgoat Ranger
use vellum_card::cost::{Chosen, Measure};
static KITHKIN_SOLDIER: CardDef = Token::KithkinSoldierToken.card();

pub static CARD: CardDef = Printed::CloudgoatRanger
    .abilities(&[
        when_enters(&create_tokens(you(), &KITHKIN_SOLDIER, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Kithkin),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(3),
            },
        )]))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&KITHKIN_SOLDIER]);
