// Generated from the card store by `just card header`: notes go below the end marker.
//! Get Out {U}{U}
//! Instant
//!
//! Choose one —
//! • Counter target creature or enchantment spell.
//! • Return one or two target creatures and/or enchantments you own to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GetOut
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &counter(target()),
            &[TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
                    Filter::Owned(&Players::You),
                ]),
            )
            .range(1, 2)],
        ),
    ]))])
    .card();
