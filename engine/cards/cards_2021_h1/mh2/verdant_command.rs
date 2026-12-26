// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Command {1}{G}
//! Instant
//!
//! Choose two —
//! • Target player creates two tapped 1/1 green Squirrel creature tokens.
//! • Counter target loyalty ability of a planeswalker.
//! • Exile target card from a graveyard.
//! • Target player gains 3 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::VerdantCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &create_tapped_tokens(target_player(), &SQUIRREL, 2),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &counter(target()),
                &[TargetSpec::one(TargetKind::LoyaltyAbility, Filter::Any)],
            ),
            Mode::new(&exile(target()), &[TargetSpec::graveyard_card(Filter::Any)]),
            Mode::new(&gain_life(target_player(), 3), &[TargetSpec::player()]),
        ],
    ))])
    .card()
    .creating(&[&SQUIRREL]);
