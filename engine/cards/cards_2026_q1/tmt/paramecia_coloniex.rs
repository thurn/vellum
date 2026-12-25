// Generated from the card store by `just card header`: notes go below the end marker.
//! Paramecia Coloniex {1}{B}
//! Creature — Zombie Worm, 2/2
//!
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! When this creature dies, you may exile it. When you do, put target creature card from your
//! graveyard on top of your library.
// End of the generated card header.
// Provisional (unread d77a9b2574e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParameciaColoniex
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
