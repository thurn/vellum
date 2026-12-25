// Generated from the card store by `just card header`: notes go below the end marker.
//! Fomori Vault
//! Land
//!
//! {T}: Add {C}.
//! {3}, {T}, Discard a card: Look at the top X cards of your library, where X is the number of
//! artifacts you control. Put one of those cards into your hand and the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FomoriVault
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .where_x()
        .effect(&dig_looking(
            you(),
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            taken_into_hand(1),
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .card();
