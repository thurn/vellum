// Generated from the card store by `just card header`: notes go below the end marker.
//! Woolly Razorback {2}{W}{W}
//! Creature — Boar Beast, 7/7
//!
//! This creature enters with three ice counters on it.
//! As long as this creature has an ice counter on it, prevent all combat damage it would deal and
//! it has defender.
//! Whenever this creature blocks, remove an ice counter from it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ICED: Condition = Condition::Is(Objects::This, Filter::WithCounter(Some(CounterKind::Ice)));
static ITS_COMBAT: DamageMatch = DamageMatch {
    source: Filter::OneOf(&Objects::This),
    to: None,
    combat: Some(true),
};

pub static CARD: CardDef = Printed::WoollyRazorback
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Ice,
            &Amount::Fixed(3),
        )),
        Ability::replacing(&Replacement::prevents_damage_matching(&ITS_COMBAT)).only_if(&ICED),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(ICED),
            modifications: &[Modification::AddKeywords(Keywords::DEFENDER)],
        }),
        Ability::triggered(&Trigger::BLOCKS).effect(&remove_counters(this(), CounterKind::Ice, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(3).refers(&[(1, Reference::It)]),
    ])
    .card();
