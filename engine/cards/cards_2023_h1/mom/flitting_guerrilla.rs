// Generated from the card store by `just card header`: notes go below the end marker.
//! Flitting Guerrilla {2}{B}
//! Creature — Faerie Rogue, 2/2
//!
//! Flying
//! When this creature dies, each player mills two cards. Then you may exile this card. When you do,
//! put target creature or battle card from your graveyard on top of your library. (To mill two
//! cards, a player puts the top two cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlittingGuerrilla
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            mill(each_player(), 2),
            may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
            reflexive(if_you_do(), 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::BATTLE),
                ]),
                Filter::Whose(&Players::You),
            ])))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .card();
