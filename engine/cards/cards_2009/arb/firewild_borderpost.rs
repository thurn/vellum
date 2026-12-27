// Generated from the card store by `just card header`: notes go below the end marker.
//! Firewild Borderpost {1}{R}{G}
//! Artifact
//!
//! You may pay {1} and return a basic land you control to its owner's hand rather than pay this
//! spell's mana cost.
//! This artifact enters tapped.
//! {T}: Add {R} or {G}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Types(Types::LAND),
]);

pub static CARD: CardDef = Printed::FirewildBorderpost
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
    ])
    .casting(&[CastingOption::alternative(
        mana("{1}"),
        &[CostPart::return_to_hand(BASIC_LAND)],
    )])
    .card();
