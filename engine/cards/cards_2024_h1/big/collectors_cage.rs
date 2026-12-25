// Generated from the card store by `just card header`: notes go below the end marker.
//! Collector's Cage {1}{W}
//! Artifact
//!
//! Hideaway 5 (When this artifact enters, look at the top five cards of your library, exile one
//! face down, then put the rest on the bottom in a random order.)
//! {1}, {T}: Put a +1/+1 counter on target creature you control. Then if you control three or more
//! creatures with different powers, you may play the exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THREE_DIFFERENT_POWERS: Condition = Condition::Compare(
    Amount::Distinct(
        Quality::Power,
        &permanents(Filter::All(&[creature(), yours()])),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::CollectorsCage
    .abilities(&[
        Ability::hideaway(5),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                if_then(
                    THREE_DIFFERENT_POWERS,
                    &may_play_free(you(), Objects::ExiledWithThis),
                ),
            ])),
    ])
    .card();
