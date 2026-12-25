// Generated from the card store by `just card header`: notes go below the end marker.
//! Mines of Moria
//! Legendary Land
//!
//! Mines of Moria enters tapped unless you control a legendary creature.
//! {T}: Add {R}.
//! {3}{R}, {T}, Exile three cards from your graveyard: Create two Treasure tokens.
// End of the generated card header.
// Provisional (unread 6c7f326298f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::MinesOfMoria
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::of(
            mana("{3}{R}"),
            &[
                CostPart::TAP,
                CostPart::exile(3, Zone::Graveyard, Filter::Any),
            ],
        ))
        .effect(&create_tokens(you(), &TREASURE, 2)),
    ])
    .card()
    .creating(&[&TREASURE]);
