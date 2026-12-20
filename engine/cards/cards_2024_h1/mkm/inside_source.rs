// Generated from the card store by `just card header`: notes go below the end marker.
//! Inside Source {2}{W}
//! Creature — Human Citizen, 1/1
//!
//! When this creature enters, create a 2/2 white and blue Detective creature token.
//! {3}, {T}: Target Detective you control gets +2/+0 and gains vigilance until end of turn.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft 7572fa8b6220: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Inside Source
static DETECTIVE: CardDef = Token::DetectiveToken.card();

pub static CARD: CardDef = Printed::InsideSource
    .abilities(&[
        when_enters(&create_tokens(you(), &DETECTIVE, 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Detective),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&DETECTIVE]);
