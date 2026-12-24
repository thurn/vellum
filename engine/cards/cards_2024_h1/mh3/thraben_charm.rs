// Generated from the card store by `just card header`: notes go below the end marker.
//! Thraben Charm {1}{W}
//! Instant
//!
//! Choose one —
//! • Thraben Charm deals damage equal to twice the number of creatures you control to target
//! creature.
//! • Destroy target enchantment.
//! • Exile any number of target players' graveyards.
// End of the generated card header.

use crate::prelude::*;

/// "Twice the number of creatures you control".
const TWICE_YOUR_CREATURES: Amount = Amount::Sum(&YOUR_CREATURES, &YOUR_CREATURES);
const YOUR_CREATURES: Amount = Amount::Count(&permanents(creature_you_control()));

pub static CARD: CardDef = Printed::ThrabenCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: TWICE_YOUR_CREATURES,
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
        ),
        Mode::new(
            &exile(cards_in(
                Zone::Graveyard,
                &nth_target_player(0),
                Filter::Any,
            )),
            &[TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any)],
        ),
    ]))])
    .card();
