// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnivorous Flytrap {2}{G}
//! Creature — Plant, 2/4
//!
//! Delirium — Whenever this creature enters or attacks, if there are four or more card types among
//! cards in your graveyard, distribute two +1/+1 counters among one or two target creatures. Then
//! if there are six or more card types among cards in your graveyard, double the number of +1/+1
//! counters on those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

const SIX_TYPES: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(6),
);

pub static CARD: CardDef = Printed::OmnivorousFlytrap
    .abilities(
        &[Ability::triggered(&Trigger::ENTERS.also(&Trigger::ATTACKS))
            .only_if(&DELIRIUM)
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&sequence(&[
                distribute_counters(CounterKind::PlusOne, 2),
                if_then(SIX_TYPES, &double_counters(target(), CounterKind::PlusOne)),
            ]))],
    )
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
