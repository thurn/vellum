// Generated from the card store by `just card header`: notes go below the end marker.
//! Sash and Waistcoat, Unmen {1}{U}
//! Legendary Creature — Insect Rogue, 2/2
//!
//! Whenever a face-down creature attacks one of your opponents, it can't be blocked this combat.
//! {3}: Manifest the top card of your library. Any player may activate this ability but only as a
//! sorcery. (To manifest a card, put it onto the battlefield face down as a 2/2 creature. Turn it
//! face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE_DOWN_ATTACKS_OPPONENT: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::FaceDown,
        Filter::AttackingPlayer(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::SashAndWaistcoatUnmen
    .abilities(&[
        Ability::triggered(&FACE_DOWN_ATTACKS_OPPONENT).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::TriggeredOn),
                when: When::AsUsual,
            },
            Duration::EndOfCombat,
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .effect(&Effect::manifest_top(&Players::You, 1))
            .any_player()
            .as_a_sorcery(),
    ])
    .card();
