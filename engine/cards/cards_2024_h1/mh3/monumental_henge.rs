// Generated from the card store by `just card header`: notes go below the end marker.
//! Monumental Henge
//! Land
//!
//! This land enters tapped unless you control a Plains.
//! {T}: Add {W}.
//! {2}{W}{W}, {T}: Look at the top five cards of your library. You may reveal a historic card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifacts, legendaries, and Sagas are historic."
const HISTORIC: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Subtype(Subtype::Saga),
]);

pub static CARD: CardDef = Printed::MonumentalHenge
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Plains),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{2}{W}{W}"), &[CostPart::TAP])).effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(HISTORIC)),
            LibraryOrder::Random,
        )),
    ])
    .card();
