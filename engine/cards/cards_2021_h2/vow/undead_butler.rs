// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Butler {1}{B}
//! Creature — Zombie, 1/2
//!
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! When this creature dies, you may exile it. When you do, return target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 763f1b809882, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndeadButler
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
            .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
