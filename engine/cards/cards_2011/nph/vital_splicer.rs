// Generated from the card store by `just card header`: notes go below the end marker.
//! Vital Splicer {3}{G}
//! Creature — Phyrexian Human Artificer, 1/1
//!
//! When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
//! {1}: Regenerate target Golem you control.
// End of the generated card header.
// Phase draft 4f4c9ce81c1f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Vital Splicer
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::VitalSplicer
    .abilities(&[
        when_enters(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
        Ability::activated(Cost::mana(mana("{1}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Golem),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&regenerate(target())),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
