// Generated from the card store by `just card header`: notes go below the end marker.
//! Lychguard {2}{B}
//! Artifact Creature — Necron, 2/3
//!
//! Guardian Protocols — {3}{B}, Sacrifice this creature: Return all legendary creature cards from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 9b56495a0e7a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lychguard
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{B}"), &[CostPart::SACRIFICE])).effect(
            &return_to_hand(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            )),
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Guardian Protocols")])
    .card();
