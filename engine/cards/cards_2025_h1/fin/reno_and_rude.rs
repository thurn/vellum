// Generated from the card store by `just card header`: notes go below the end marker.
//! Reno and Rude {1}{B}
//! Legendary Creature — Human Assassin, 2/1
//!
//! Menace
//! Whenever Reno and Rude deals combat damage to a player, exile the top card of that player's
//! library. Then you may sacrifice another creature or artifact. If you do, you may play the exiled
//! card this turn, and mana of any type can be spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may sacrifice another creature or artifact".
const MAY_SACRIFICE: Effect = may(
    you(),
    &sacrifice_another(you(), Filter::Types(Types::CREATURE.union(Types::ARTIFACT))),
);

pub static CARD: CardDef = Printed::RenoAndRude
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            exile(top_of_library(&that_player(), 1)),
            // The sacrifice is offered even if the library had no card to exile.
            if_else(
                Condition::Did,
                &for_each_object(
                    those(),
                    &sequence(&[
                        MAY_SACRIFICE,
                        if_then(
                            if_you_do(),
                            &permit_cast(
                                you(),
                                Objects::Each,
                                Duration::EndOfTurn,
                                CastTerms::PLAIN.played().worded_this_turn().any_mana(),
                            ),
                        ),
                    ]),
                ),
                &MAY_SACRIFICE,
            ),
        ])),
    ])
    .card();
