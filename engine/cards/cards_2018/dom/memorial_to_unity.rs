// Generated from the card store by `just card header`: notes go below the end marker.
//! Memorial to Unity
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {2}{G}, {T}, Sacrifice this land: Look at the top five cards of your library. You may reveal a
//! creature card from among them and put it into your hand. Then put the rest on the bottom of your
//! library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemorialToUnity
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(
            mana("{2}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Random,
        )),
    ])
    .wordings(&[Wording::of(2)
        .joined(&[Join::Stop, Join::StopThen])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
