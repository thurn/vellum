// Generated from the card store by `just card header`: notes go below the end marker.
//! Leonardo, Leader in Blue {W}
//! Legendary Creature — Mutant Ninja Turtle, 2/1
//!
//! Sneak {3}{W}{W} (You may cast this spell for {3}{W}{W} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. He enters tapped and attacking.)
//! When Leonardo enters, if his sneak cost was paid, creatures you control get +2/+0 until end of
//! turn.
//! {1}{W}: Leonardo gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 992b8453c7a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeonardoLeaderInBlue
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Sneak))
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{3}{W}{W}"))])
    .card();
