// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieves' Guild Enforcer {B}
//! Creature — Human Rogue, 1/1
//!
//! Flash
//! Whenever this creature or another Rogue you control enters, each opponent mills two cards.
//! As long as an opponent has eight or more cards in their graveyard, this creature gets +2/+1 and
//! has deathtouch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Rogue),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThievesGuildEnforcer
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&mill(each_opponent(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Most(
                    Players::EachOpponent,
                    &Amount::Count(&graveyard_of(&Players::You)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(8),
            )),
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
    ])
    .card();
