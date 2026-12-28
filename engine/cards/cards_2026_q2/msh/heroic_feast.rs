// Generated from the card store by `just card header`: notes go below the end marker.
//! Heroic Feast {2}{G}
//! Enchantment
//!
//! When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: You gain 3 life.")
//! Whenever you gain life, choose up to that many target creatures you control. Put a +1/+1 counter
//! on each of them.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::HeroicFeast
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 1)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                creature_you_control(),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::FOOD_TOKEN;

    const FEAST: &str = Card::HeroicFeast;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Heroic Feast puts a counter on each of up to as many creatures as the life gained",
    )
    .permanents(
        P0,
        &[
            Permanent::new(FEAST),
            Permanent::new(Prop::Vanilla),
            Permanent::new(Prop::GreenCreature),
            Permanent::new(Card::Forest),
            Permanent::new(Card::Forest),
            Permanent::token(FOOD_TOKEN),
        ],
    )
    .actions(&[
        ME.activates(FOOD_TOKEN, 0),
        Resolve,
        ME.target_count(2),
        ME.targets(Prop::Vanilla),
        Resolve,
        ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
        ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
    ])];
}
