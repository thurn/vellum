// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Bolt, Inhuman King {2}{W}{U}
//! Legendary Creature — Inhuman Noble Hero, 3/3
//!
//! Flying
//! Whenever you cast a noncreature spell, Black Bolt gets +2/+2 until end of turn.
//! Lethal Voice — Whenever Black Bolt becomes the target of a spell or ability an opponent
//! controls, destroy target nonland permanent that player controls.
// End of the generated card header.
// Provisional (unread 3130688d6190, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackBoltInhumanKing
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            )
            .that_player_controls(),
        )
        .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Lethal Voice")])
    .card();
