// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog, the Defiler {10}
//! Legendary Creature — Eldrazi, 7/7
//!
//! When you cast this spell, target opponent exiles the top half of their library, rounded up.
//! Ward—Sacrifice two permanents.
//! Ulamog enters with a number of +1/+1 counters on it equal to the greatest mana value among cards
//! in exile.
//! Ulamog has annihilator X, where X is the number of +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEM: Players = nth_target_player(0);

/// "Half their library, rounded up".
const HALF_THEIR_LIBRARY: Amount = Amount::Half {
    of: &Amount::Count(&library_of(&THEM)),
    round_up: true,
};

/// "The greatest mana value among cards in exile": a token there is no card.
static GREATEST_IN_EXILE: Amount = Amount::Greatest(
    Stat::ManaValue,
    &Objects::All {
        zone: Zone::Exile,
        filter: nontoken(),
    },
);

/// "Defending player sacrifices X permanents", where X is the number of +1/+1 counters on
/// Ulamog.
static SACRIFICE_X: Effect = Effect::SacrificeChosen {
    player: Players::DefendingPlayer,
    filter: Filter::Any,
    count: Amount::Counters(Objects::This, CounterKind::PlusOne),
    distinct_types: Types::NONE,
    other: false,
};

pub static CARD: CardDef = Printed::UlamogTheDefiler
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::opponent())
            .effect(&exile(top_of_library_amount(&THEM, &HALF_THEIR_LIBRARY))),
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice_n(Filter::Any, 2)])),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &GREATEST_IN_EXILE,
        )),
        Ability::annihilator_x(&SACRIFICE_X),
    ])
    .card();
