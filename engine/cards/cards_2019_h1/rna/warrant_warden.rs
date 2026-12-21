// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrant {W/U}{W/U}
//! Instant
//!
//! Put target attacking or blocking creature on top of its owner's library.
//!
//! Warden {3}{W}{U}
//! Sorcery
//!
//! Create a 4/4 white and blue Sphinx creature token with flying and vigilance.
// End of the generated card header.
// Phase draft 2d92d4a2335b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Warrant // Warden
static SPHINX: CardDef = Token::SphinxToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::WarrantWarden,
    PrintedShape::Warrant,
    &[
        Printed::Warrant.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top))]),
        Printed::Warden.abilities(&[Ability::spell().effect(&create_tokens(you(), &SPHINX, 1))]),
    ],
)
.creating(&[&SPHINX]);
