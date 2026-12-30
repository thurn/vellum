// Generated from the card store by `just card header`: notes go below the end marker.
//! Greel, Mind Raker {3}{B}{B}
//! Legendary Creature — Horror Spellshaper, 3/3
//!
//! {X}{B}, {T}, Discard two cards: Target player discards X cards at random.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreelMindRaker
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{B}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
        ],
    ))
    .target(&TargetSpec::player())
    .effect(&discard_at_random(target_player(), x()))])
    .card();
