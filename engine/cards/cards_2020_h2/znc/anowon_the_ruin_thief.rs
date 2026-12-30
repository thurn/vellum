// Generated from the card store by `just card header`: notes go below the end marker.
//! Anowon, the Ruin Thief {2}{U}{B}
//! Legendary Creature — Vampire Rogue, 2/4
//!
//! Other Rogues you control get +1/+1.
//! Whenever one or more Rogues you control deal combat damage to a player, that player mills a card
//! for each 1 damage dealt to them. If the player mills at least one creature card this way, you
//! draw a card. (To mill a card, a player puts the top card of their library into their graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_ROGUES: Filter = Filter::All(&[
    Filter::Whose(&Players::You),
    Filter::Subtype(Subtype::Rogue),
]);

const CREATURE_CARDS_MILLED: Objects =
    Objects::Matching(&Objects::Milled, Filter::Types(Types::CREATURE));

pub static CARD: CardDef = Printed::AnowonTheRuinThief
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(YOUR_ROGUES)),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::combat_damage_batch(
            YOUR_ROGUES,
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            Effect::Mill {
                player: Players::ThatPlayer,
                count: Amount::Carried,
            },
            if_then(
                Condition::Compare(
                    Amount::Count(&CREATURE_CARDS_MILLED),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
            ),
        ])),
    ])
    .card();
