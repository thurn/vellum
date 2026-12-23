// Generated from the card store by `just card header`: notes go below the end marker.
//! Vito, Thorn of the Dusk Rose {2}{B}
//! Legendary Creature — Vampire Cleric, 1/3
//!
//! Whenever you gain life, target opponent loses that much life.
//! {3}{B}{B}: Creatures you control gain lifelink until end of turn.
// End of the generated card header.
// Phase draft 04f851b5ed5d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VitoThornOfTheDuskRose
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Carried,
            }),
        Ability::activated(Cost::mana(mana("{3}{B}{B}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
