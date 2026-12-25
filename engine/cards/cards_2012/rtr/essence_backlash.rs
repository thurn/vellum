// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Backlash {2}{U}{R}
//! Instant
//!
//! Counter target creature spell. Essence Backlash deals damage equal to that spell's power to its
//! controller.
// End of the generated card header.
// Provisional (unread 875628d0a707, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceBacklash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            counter(target()),
            Effect::DealDamage {
                to: Recipients::Players(controller_of(target())),
                amount: Amount::Power(target()),
            },
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Spell)),
        (2, Reference::It),
    ])])
    .card();
