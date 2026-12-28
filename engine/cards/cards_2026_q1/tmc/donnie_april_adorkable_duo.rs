// Generated from the card store by `just card header`: notes go below the end marker.
//! Donnie & April, Adorkable Duo {4}{U}
//! Legendary Creature — Mutant Ninja Human Turtle, 3/3
//!
//! When Donnie & April enter, choose one or both. Each mode must target a different player.
//! • Target player draws two cards.
//! • Target player returns an artifact, instant, or sorcery card from their graveyard to their
//! hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 2),
    &[
        Mode::new(&draw(target_player(), 2), &[TargetSpec::player()]),
        Mode::new(
            &sequence(&[
                choose_cards_among(
                    target_player(),
                    cards_in(
                        Zone::Graveyard,
                        &target_player(),
                        Filter::Types(
                            Types::ARTIFACT
                                .union(Types::INSTANT)
                                .union(Types::SORCERY),
                        ),
                    ),
                    1,
                ),
                return_to_hand(those()),
            ]),
            &[TargetSpec::player()],
        ),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::DonnieAprilAdorkableDuo
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();
