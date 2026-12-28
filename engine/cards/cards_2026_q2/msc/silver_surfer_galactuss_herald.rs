// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Surfer, Galactus's Herald {5}
//! Legendary Creature — Alien Hero, 4/5
//!
//! Flying
//! When Silver Surfer enters, you may search your library for a card named Galactus, Devourer of
//! Worlds, reveal it, put it into your hand, then shuffle.
//! Whenever Silver Surfer deals combat damage to a player, until the end of your next turn, target
//! creature attacks that player each combat if able.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverSurferGalactussHerald
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Named("Galactus, Devourer of Worlds"),
                Found::RevealToHand,
            ),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::permanent(creature()))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::ThatPlayer,
                    what: Governed::AttacksPlayerIfAble(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfYourNextTurn,
            )),
    ])
    .card();
