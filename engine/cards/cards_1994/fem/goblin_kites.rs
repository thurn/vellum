// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Kites {1}{R}
//! Enchantment
//!
//! {R}: Target creature you control with toughness 2 or less gains flying until end of turn. Flip a
//! coin at the beginning of the next end step. If you lose the flip, sacrifice that creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinKites
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                toughness_at_most(2),
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                flip_coin(you()),
                if_then(
                    if_you_lose_the_flip(),
                    &sacrifice(carried_objects_you_control()),
                ),
            ]),
        ),
    ])
    .card();
