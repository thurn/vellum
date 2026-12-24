// Generated from the card store by `just card header`: notes go below the end marker.
//! Yathan Roadwatcher {1}{W}{B}{G}
//! Creature — Human Scout, 3/3
//!
//! When this creature enters, if you cast it, mill four cards. When you do, return target creature
//! card with mana value 3 or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MILL_FOUR: Effect = sequence(&[mill(you(), 4), reflexive(Condition::Did, 1)]);

pub static CARD: CardDef = Printed::YathanRoadwatcher
    .abilities(&[
        when_enters(&MILL_FOUR).only_if(&Condition::Cast(Objects::This)),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
            ])))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
