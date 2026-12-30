// Generated from the card store by `just card header`: notes go below the end marker.
//! Confession Dial {3}
//! Artifact
//!
//! When this artifact enters, surveil 3.
//! {T}: Target legendary creature card in your graveyard gains escape until end of turn. The escape
//! cost is equal to its mana cost plus exile three other cards from your graveyard. (You may cast
//! it from your graveyard for its escape cost this turn.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConfessionDial
    .abilities(&[
        when_enters(&surveil(you(), 3)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])))
            .effect(&modify(
                target(),
                &[Modification::GrantEscapeFor(3)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
