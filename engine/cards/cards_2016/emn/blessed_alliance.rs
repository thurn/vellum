// Generated from the card store by `just card header`: notes go below the end marker.
//! Blessed Alliance {1}{W}
//! Instant
//!
//! Escalate {2} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or more —
//! • Target player gains 4 life.
//! • Untap up to two target creatures.
//! • Target opponent sacrifices an attacking creature of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlessedAlliance
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(&gain_life(target_player(), 4), &[TargetSpec::player()]),
                Mode::new(
                    &Effect::Untap(target()),
                    &[TargetSpec::up_to(2, TargetKind::Permanent, creature())],
                ),
                Mode::new(
                    &sacrifice_chosen(
                        target_player(),
                        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                        1,
                    ),
                    &[TargetSpec::opponent()],
                ),
            ],
        )
        .escalating(mana("{2}")),
    )])
    .card();
