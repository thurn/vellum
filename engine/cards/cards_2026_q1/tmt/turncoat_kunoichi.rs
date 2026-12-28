// Generated from the card store by `just card header`: notes go below the end marker.
//! Turncoat Kunoichi {2}{W}
//! Creature — Mutant Ninja Fox, 3/2
//!
//! Sneak {2}{W}{B} (You may cast this spell for {2}{W}{B} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. It enters tapped and attacking.)
//! When this creature enters, choose target creature an opponent controls. Exile that creature
//! until this creature leaves the battlefield. If this creature's sneak cost was paid, instead
//! exile the chosen creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurncoatKunoichi
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&if_else(
            Condition::Paid(CastingKind::Sneak),
            &exile(target()),
            &exile_until_this_leaves(target()),
        ))])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{2}{W}{B}"))])
    .card();
