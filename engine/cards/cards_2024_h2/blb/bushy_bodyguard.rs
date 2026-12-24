// Generated from the card store by `just card header`: notes go below the end marker.
//! Bushy Bodyguard {1}{G}
//! Creature — Squirrel Warrior, 2/1
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! When this creature enters, you may forage. If you do, put two +1/+1 counters on it. (To forage,
//! exile three cards from your graveyard or sacrifice a Food.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BushyBodyguard
    .abilities(&[
        Ability::offspring(),
        when_enters(&sequence(&[
            may_pay_cost(you(), Cost::part(&CostPart::FORAGE)),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 2),
            ),
        ])),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
