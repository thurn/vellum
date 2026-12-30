// Generated from the card store by `just card header`: notes go below the end marker.
//! Yarus, Roar of the Old Gods {2}{R}{G}
//! Legendary Creature — Centaur Druid, 4/4
//!
//! Other creatures you control have haste.
//! Whenever one or more face-down creatures you control deal combat damage to a player, draw a
//! card.
//! Whenever a face-down creature you control dies, return it to the battlefield face down under its
//! owner's control if it's a permanent card, then turn it face up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const FACE_DOWN: Filter = Filter::All(&[creature(), yours(), Filter::FaceDown]);
/// The card that the creature became in its owner's graveyard.
const IT: Objects = Objects::TriggeredOnIn(Zone::Graveyard);

pub static CARD: CardDef = Printed::YarusRoarOfTheOldGods
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::combat_damage_batch(
            FACE_DOWN,
            Players::EachPlayer,
        ))
        .effect(&draw(you(), 1)),
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::A(FACE_DOWN))).effect(
            &if_then(
                Condition::Is(IT, Filter::Types(Types::PERMANENT)),
                &sequence(&[
                    Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::ReturnFaceDown(IT))),
                    turn_face_up(those()),
                ]),
            ),
        ),
    ])
    .card();
