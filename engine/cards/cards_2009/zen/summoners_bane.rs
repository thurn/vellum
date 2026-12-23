// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoner's Bane {2}{U}{U}
//! Instant
//!
//! Counter target creature spell. Create a 2/2 blue Illusion creature token.
// End of the generated card header.
// Phase draft 6b1393ba23a8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Summoner's Bane
static ILLUSION: CardDef = Token::IllusionToken.card();

pub static CARD: CardDef = Printed::SummonersBane
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            counter(target()),
            create_tokens(you(), &ILLUSION, 1),
        ]))])
    .card()
    .creating(&[&ILLUSION]);
