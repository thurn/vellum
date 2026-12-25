// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Scheming Gorgon {4}{B}{B}
//! Legendary Planeswalker — Vraska, loyalty 5
//!
//! +2: Creatures you control get +1/+0 until end of turn.
//! −3: Destroy target creature.
//! −10: Until end of turn, creatures you control gain deathtouch and "Whenever this creature deals
//! damage to an opponent, that player loses the game."
// End of the generated card header.
// Provisional (unread ed7449ccb1b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VraskaSchemingGorgon
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-10)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&lose_game(that_player()))
    ])
    .card();
