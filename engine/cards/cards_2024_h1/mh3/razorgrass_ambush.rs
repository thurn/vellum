// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorgrass Ambush {1}{W}
//! Instant
//!
//! Razorgrass Ambush deals 3 damage to target attacking or blocking creature.
//!
//! Razorgrass Field
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RazorgrassAmbush,
    PrintedShape::RazorgrassAmbush,
    &[
        Printed::RazorgrassAmbush.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            })]),
        Printed::RazorgrassField.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
