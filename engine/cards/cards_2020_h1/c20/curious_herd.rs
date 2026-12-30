// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Herd {3}{G}
//! Instant
//!
//! Choose target opponent. You create X 3/3 green Beast creature tokens, where X is the number of
//! artifacts that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Curious Herd
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::CuriousHerd
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::opponent())
        .effect(&create_tokens_arriving(
            you(),
            &BEAST,
            Amount::Count(&permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::ARTIFACT),
            )),
            Arrival::NONE,
        ))])
    .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::Stop])])
    .card()
    .creating(&[&BEAST]);
