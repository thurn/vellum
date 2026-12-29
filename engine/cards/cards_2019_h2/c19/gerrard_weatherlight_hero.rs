// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard, Weatherlight Hero {2}{R}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! First strike
//! When Gerrard dies, exile it and return to the battlefield all artifact and creature cards in
//! your graveyard that were put there from the battlefield this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_CREATURE_FROM_BATTLEFIELD: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
    Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Battlefield),
    },
]);

pub static CARD: CardDef = Printed::GerrardWeatherlightHero
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        return_to_battlefield(cards_in(
            Zone::Graveyard,
            &Players::You,
            ARTIFACT_OR_CREATURE_FROM_BATTLEFIELD,
        )),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
