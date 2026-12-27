// Generated from the card store by `just card header`: notes go below the end marker.
//! Jund Charm {B}{R}{G}
//! Instant
//!
//! Choose one —
//! • Exile target player's graveyard.
//! • Jund Charm deals 2 damage to each creature.
//! • Put two +1/+1 counters on target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JundCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &exile(graveyard_of(&target_player())),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                amount: Amount::Fixed(2),
            },
            &[],
        ),
        Mode::new(
            &add_counters(target(), CounterKind::PlusOne, 2),
            &[TargetSpec::creature()],
        ),
    ]))])
    .card();
