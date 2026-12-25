// Generated from the card store by `just card header`: notes go below the end marker.
//! Body Snatcher {2}{B}{B}
//! Creature — Phyrexian Minion, 2/2
//!
//! When this creature enters, exile it unless you discard a creature card.
//! When this creature dies, exile it and return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread 27d9d90c1f38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodySnatcher
    .abilities(&[
        when_enters(&unless(
            &exile(this()),
            you(),
            Cost::of_parts(&[CostPart::discard(Filter::Types(Types::CREATURE))]),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                exile(Objects::TriggeredOnIn(Zone::Graveyard)),
                return_to_battlefield(target()),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
    ])
    .card();
