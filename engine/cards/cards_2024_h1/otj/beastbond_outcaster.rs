// Generated from the card store by `just card header`: notes go below the end marker.
//! Beastbond Outcaster {2}{G}
//! Creature — Human Druid, 3/3
//!
//! When this creature enters, if you control a creature with power 4 or greater, draw a card.
//! Plot {1}{G} (You may pay {1}{G} and exile this card from your hand. Cast it as a sorcery on a
//! later turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Phase draft be073112668d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastbondOutcaster
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
        Ability::plot(mana("{1}{G}")),
    ])
    .card();
