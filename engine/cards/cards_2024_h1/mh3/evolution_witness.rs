// Generated from the card store by `just card header`: notes go below the end marker.
//! Evolution Witness {2}{G}
//! Creature — Elf Shaman Mutant, 2/1
//!
//! {1}{G}: Adapt 2. (If this creature has no +1/+1 counters on it, put two +1/+1 counters on it.)
//! Whenever one or more +1/+1 counters are put on this creature, return target permanent card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvolutionWitness
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&Effect::Adapt(2)),
        Ability::triggered(
            &const {
                Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This)
                    .batched()
            },
        )
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card();
