// Generated from the card store by `just card header`: notes go below the end marker.
//! The Prydwen, Steel Flagship {4}{W}{W}
//! Legendary Artifact — Vehicle, 6/6
//!
//! Flying
//! Whenever another nontoken artifact you control enters, create a 2/2 white Human Knight creature
//! token with "This token gets +2/+2 as long as an artifact entered the battlefield under your
//! control this turn."
//! Crew 2
// End of the generated card header.
// Provisional (unread f56caf17f9c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Prydwen, Steel Flagship
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static HUMAN_KNIGHT: CardDef = Token::HumanKnightToken
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();

pub static CARD: CardDef = Printed::ThePrydwenSteelFlagship
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &HUMAN_KNIGHT, 1)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&HUMAN_KNIGHT]);
