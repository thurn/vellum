// Generated from the card store by `just card header`: notes go below the end marker.
//! Static Net {3}{W}
//! Enchantment
//!
//! When this enchantment enters, exile target nonland permanent an opponent controls until this
//! enchantment leaves the battlefield.
//! When this enchantment enters, you gain 2 life and create a tapped Powerstone token. (It's an
//! artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Phase draft c9cda05e1b09: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::StaticNet
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        when_enters(&sequence(&[
            gain_life(you(), 2),
            create_tapped_tokens(you(), &POWERSTONE, 1),
        ])),
    ])
    .card()
    .creating(&[&POWERSTONE]);
