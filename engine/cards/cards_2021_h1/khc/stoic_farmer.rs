// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Farmer {3}{W}
//! Creature — Dwarf Peasant, 3/3
//!
//! When this creature enters, search your library for a basic Plains card and reveal it. If an
//! opponent controls more lands than you, put it onto the battlefield tapped. Otherwise, put it
//! into your hand. Then shuffle.
//! Foretell {1}{W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    yours(),
])));

const BASIC_PLAINS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Plains),
    Filter::Supertypes(Supertypes::BASIC),
]);

pub static CARD: CardDef = Printed::StoicFarmer
    .abilities(&[
        when_enters(&if_else(
            Condition::Compare(
                Amount::Most(Players::EachOpponent, &YOUR_LANDS),
                Comparison::MoreThan,
                YOUR_LANDS,
            ),
            &search(you(), BASIC_PLAINS, Found::OntoBattlefieldTapped),
            &search(you(), BASIC_PLAINS, Found::RevealToHand),
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{W}"))])
    .card();
