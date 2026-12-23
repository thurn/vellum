// Generated from the card store by `just card header`: notes go below the end marker.
//! Realm of Koh
//! Land
//!
//! This land enters tapped unless you control a basic land.
//! {T}: Add {B}.
//! {3}{B}, {T}: Create a 1/1 colorless Spirit creature token with "This token can't block or be
//! blocked by non-Spirit creatures."
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::SPIRIT_AMONG_SPIRITS;

pub static CARD: CardDef = Printed::RealmOfKoh
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SPIRIT_AMONG_SPIRITS,
            1,
        )),
    ])
    .card()
    .creating(&[&SPIRIT_AMONG_SPIRITS]);
