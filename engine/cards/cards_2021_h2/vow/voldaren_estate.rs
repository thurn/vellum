// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Estate
//! Land
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast a Vampire spell.
//! {5}, {T}: Create a Blood token. This ability costs {1} less to activate for each Vampire you
//! control. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread fb34b4dfd84e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::VoldarenEstate
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::any_color(1),
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Subtype(Subtype::Vampire),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ]))))
            .effect(&create_tokens(you(), &BLOOD, 1)),
    ])
    .card()
    .creating(&[&BLOOD]);
