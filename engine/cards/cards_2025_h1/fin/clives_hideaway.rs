// Generated from the card store by `just card header`: notes go below the end marker.
//! Clive's Hideaway
//! Land — Town
//!
//! Hideaway 4 (When this land enters, look at the top four cards of your library, exile one face
//! down, then put the rest on the bottom in a random order.)
//! {T}: Add {C}.
//! {2}, {T}: You may play the exiled card without paying its mana cost if you control four or more
//! legendary creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_LEGENDARY_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Supertypes(Supertypes::LEGENDARY),
        creature(),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::ClivesHideaway
    .abilities(&[
        Ability::hideaway(4),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&if_then(
            FOUR_LEGENDARY_CREATURES,
            &may_play_free(you(), Objects::ExiledWithThis),
        )),
    ])
    .card();
