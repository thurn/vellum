// Generated from the card store by `just card header`: notes go below the end marker.
//! Naya Charm {R}{G}{W}
//! Instant
//!
//! Choose one —
//! • Naya Charm deals 3 damage to target creature.
//! • Return target card from a graveyard to its owner's hand.
//! • Tap all creatures target player controls.
// End of the generated card header.
// Provisional (unread 3762e6087a3b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NayaCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
        ),
        Mode::new(
            &Effect::Tap(permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::CREATURE),
            )),
            &[TargetSpec::player()],
        ),
    ]))])
    .card();
