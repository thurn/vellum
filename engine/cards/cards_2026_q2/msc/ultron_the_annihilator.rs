// Generated from the card store by `just card header`: notes go below the end marker.
//! Ultron the Annihilator {3}{B}{B}
//! Legendary Artifact Creature — Robot Villain, 3/4
//!
//! Flying
//! Whenever Ultron enters or attacks, create a 2/2 colorless Robot Villain artifact creature token.
//! Whenever another artifact is put into your graveyard from the battlefield or an artifact card is
//! put into your graveyard from anywhere other than the battlefield, each opponent loses 1 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);
const ANOTHER_DIES: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    Subject::Another(ARTIFACT),
)
.whose(Players::You);
const FROM_ELSEWHERE: Trigger = Trigger::put_into_graveyard_from(
    ZoneSet::ALL.without(ZoneSet::BATTLEFIELD),
    Subject::A(ARTIFACT),
)
.whose(Players::You);
static LOSE: Effect = lose_life(each_opponent(), 1);
// Token printings as made by: Ultron the Annihilator
static ROBOT_VILLAIN: CardDef = Token::RobotVillainToken.card();
static ROBOT: Effect = create_tokens(you(), &ROBOT_VILLAIN, 1);

pub static CARD: CardDef = Printed::UltronTheAnnihilator
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&ROBOT),
        whenever_attacks(&ROBOT).in_paragraph_before(),
        Ability::triggered(&ANOTHER_DIES).effect(&LOSE),
        Ability::triggered(&FROM_ELSEWHERE)
            .effect(&LOSE)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&ROBOT_VILLAIN]);
