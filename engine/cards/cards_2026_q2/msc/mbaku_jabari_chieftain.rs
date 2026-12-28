// Generated from the card store by `just card header`: notes go below the end marker.
//! M'Baku, Jabari Chieftain {1}{G}{G}
//! Legendary Creature — Human Noble Warrior, 4/3
//!
//! At the beginning of your end step, if there is no monarch, target opponent becomes the monarch.
//! Whenever a creature attacks one of your opponents, if that player is the monarch, that creature
//! gets +1/+1 and gains trample until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MbakuJabariChieftain
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::NoMonarch)
            .target(&TargetSpec::opponent())
            .effect(&become_monarch(target_player())),
        // Any player's creature, attacking a player and never a planeswalker they control.
        Ability::triggered(
            &const { Trigger::of(TriggerEvent::Attacks, Subject::A(creature())) }
                .attacking(Players::EachOpponent),
        )
        .only_if(&Condition::Holds(
            Players::ThatPlayer,
            PlayerDesignation::Monarch,
        ))
        .effect(&modify(
            Objects::TriggeredOn,
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
