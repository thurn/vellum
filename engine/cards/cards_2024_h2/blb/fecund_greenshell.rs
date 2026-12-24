// Generated from the card store by `just card header`: notes go below the end marker.
//! Fecund Greenshell {3}{G}{G}
//! Creature — Elemental Turtle, 4/6
//!
//! Reach
//! As long as you control ten or more lands, creatures you control get +2/+2.
//! Whenever this creature or another creature you control with toughness greater than its power
//! enters, look at the top card of your library. If it's a land card, you may put it onto the
//! battlefield tapped. Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static TEN_LANDS_ANTHEM: LayerSpec = LayerSpec {
    affected: permanents(creature_you_control()),
    condition: Some(Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
        Comparison::AtLeast,
        Amount::Fixed(10),
    )),
    modifications: &[Modification::ModifyPt(2, 2)],
};

const ENTERS_TOUGH: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[
        creature(),
        yours(),
        Filter::stat(Stat::Toughness, Comparison::MoreThan, StatValue::OwnPower),
    ])),
);

static TOP_CARD: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::BattlefieldOrHand {
        tapped: true,
        only: Types::LAND,
        your_turn: false,
    },
    different: None,
};

pub static CARD: CardDef = Printed::FecundGreenshell
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&TEN_LANDS_ANTHEM),
        Ability::triggered(&ENTERS_TOUGH).effect(&dig_choose(
            you(),
            1,
            &TOP_CARD,
            LibraryRest::Top,
        )),
    ])
    .card();
