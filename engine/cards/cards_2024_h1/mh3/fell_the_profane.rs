// Generated from the card store by `just card header`: notes go below the end marker.
//! Fell the Profane {2}{B}{B}
//! Instant
//!
//! Destroy target creature or planeswalker.
//!
//! Fell Mire
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FellTheProfane,
    PrintedShape::FellTheProfane,
    &[
        Printed::FellTheProfane.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&destroy(target()))]),
        Printed::FellMire.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
