// Generated from the card store by `just card header`: notes go below the end marker.
//! Avengers Assemble! {4}{W}
//! Enchantment
//!
//! Flash
//! Heroes you control get +2/+2.
//! At the beginning of each end step, if you attacked with a Hero this turn or a Hero entered the
//! battlefield under your control this turn, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HERO: Filter = Filter::Subtype(Subtype::Hero);

/// "You attacked with a Hero this turn or a Hero entered the battlefield under your control
/// this turn."
const HERO_ACTED: Condition = Condition::Any(&[
    Condition::AttackedWith(Players::You, &HERO),
    Condition::EnteredThisTurnUnder {
        players: Players::You,
        filter: &HERO,
        another: false,
    },
]);

pub static CARD: CardDef = Printed::AvengersAssemble
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Whose(&Players::You), HERO])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&HERO_ACTED)
            .effect(&draw(you(), 1)),
    ])
    .card();
