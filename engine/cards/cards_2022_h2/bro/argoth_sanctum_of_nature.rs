// Generated from the card store by `just card header`: notes go below the end marker.
//! Argoth, Sanctum of Nature
//! Land
//!
//! This land enters tapped unless you control a legendary green creature.
//! {T}: Add {G}.
//! {2}{G}{G}, {T}: Create a 2/2 green Bear creature token, then mill three cards. Activate only as
//! a sorcery.
//! (Melds with Titania, Voice of Gaea.)
// End of the generated card header.
// Provisional (unread 241545d13261, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Argoth, Sanctum of Nature
static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::ArgothSanctumOfNature,
    PrintedShape::ArgothSanctumOfNature,
    &[Printed::ArgothSanctumOfNature
        .abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_you_control(
                1,
                &Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                    Filter::Colors(Colors::GREEN),
                ]),
            )),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
            Ability::activated(Cost::of(mana("{2}{G}{G}"), &[CostPart::TAP]))
                .as_a_sorcery()
                .effect(&sequence(&[create_tokens(you(), &BEAR, 1), mill(you(), 3)])),
        ])
        .wordings(&[Wording::of(2).joined(&[Join::Then])])],
)
.creating(&[&BEAR]);
