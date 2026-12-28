// Generated from the card store by `just card header`: notes go below the end marker.
//! Patron of the Orochi {6}{G}{G}
//! Legendary Creature — Spirit, 7/7
//!
//! Snake offering (You may cast this spell any time you could cast an instant by sacrificing a
//! Snake and paying the difference in mana costs between this and the sacrificed Snake. Mana cost
//! includes color.)
//! {T}: Untap all Forests and all green creatures. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatronOfTheOrochi
    .casting(&[CastingOption::offering(&[CostPart::sacrifice(
        Filter::Subtype(Subtype::Snake),
    )])])
    .abilities(&[Ability::activated(Cost::TAP)
        .once_each_turn()
        .effect(&Effect::Untap(permanents(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Forest),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ]),
        ]))))])
    .card();
