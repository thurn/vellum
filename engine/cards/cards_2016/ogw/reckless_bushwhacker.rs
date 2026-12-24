// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Bushwhacker {2}{R}
//! Creature — Goblin Warrior Ally, 2/1
//!
//! Surge {1}{R} (You may cast this spell for its surge cost if you or a teammate has cast another
//! spell this turn.)
//! Haste
//! When this creature enters, if its surge cost was paid, other creatures you control get +1/+0 and
//! gain haste until end of turn.
// End of the generated card header.
// Provisional (unread 6c43578815e2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecklessBushwhacker
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Surge))
        .effect(&modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::keyed(CostKeyword::Surge, mana("{1}{R}"))])
    .card();
