// Generated from the card store by `just card header`: notes go below the end marker.
//! Mikey & Mona, Mutant Sitters {2}{G}
//! Legendary Creature — Mutant Ninja Turtle Lizard, 2/2
//!
//! When Mikey & Mona enter, choose one or both. Each mode must target a different player.
//! • Target player chooses a creature they control and puts two +1/+1 counters on it.
//! • Target player returns a creature or land card from their graveyard to their hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 2),
    &[
        Mode::new(
            &sequence(&[
                choose_cards_among(
                    target_player(),
                    permanents_controlled_by(&target_player(), creature()),
                    1,
                ),
                add_counters(those(), CounterKind::PlusOne, 2),
            ]),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &sequence(&[
                choose_cards_among(
                    target_player(),
                    cards_in(
                        Zone::Graveyard,
                        &target_player(),
                        Filter::Types(Types::CREATURE.union(Types::LAND)),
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

pub static CARD: CardDef = Printed::MikeyMonaMutantSitters
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card();
