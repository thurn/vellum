// Generated from the card store by `just card header`: notes go below the end marker.
//! Purraj of Urborg {3}{B}{B}
//! Legendary Creature — Cat Warrior, 2/3
//!
//! Purraj has first strike as long as it's attacking.
//! Whenever a player casts a black spell, you may pay {B}. If you do, put a +1/+1 counter on
//! Purraj.
// End of the generated card header.
// Provisional (unread 0440310b913c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PurrajOfUrborg
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(this(), Filter::Attacking)),
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(&Trigger::casts(
            each_player(),
            Filter::Colors(Colors::BLACK),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(if_you_do(), &add_counters(this(), CounterKind::PlusOne, 1)),
        ])),
    ])
    .card();
