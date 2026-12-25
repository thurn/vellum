// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyretic Rebirth {2}{B}{R}
//! Instant
//!
//! Return target artifact or creature card from your graveyard to your hand. Pyretic Rebirth deals
//! damage equal to that card's mana value to up to one target creature or planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreticRebirth
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                yours(),
            ])),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::ManaValue(target()),
            },
        ]))])
    .card();
