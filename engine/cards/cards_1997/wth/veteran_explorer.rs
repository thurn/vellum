// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Explorer {G}
//! Creature — Human Soldier Scout, 1/1
//!
//! When this creature dies, each player may search their library for up to two basic land cards,
//! put them onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranExplorer
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&for_each_player(
            each_player(),
            &may(
                that_player(),
                &Effect::Search {
                    player: that_player(),
                    filter: Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                    count: Amount::Fixed(2),
                    found: Found::OntoBattlefield,
                },
            ),
        ))],
    )
    .card();
