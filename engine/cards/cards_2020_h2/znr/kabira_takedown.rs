// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabira Takedown {1}{W}
//! Instant
//!
//! Kabira Takedown deals damage equal to the number of creatures you control to target creature or
//! planeswalker.
//!
//! Kabira Plateau
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 605891f06c4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KabiraTakedown,
    PrintedShape::KabiraTakedown,
    &[
        Printed::KabiraTakedown.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            })]),
        Printed::KabiraPlateau.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
