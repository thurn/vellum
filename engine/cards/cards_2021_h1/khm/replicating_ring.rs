// Generated from the card store by `just card header`: notes go below the end marker.
//! Replicating Ring {3}
//! Snow Artifact
//!
//! {T}: Add one mana of any color.
//! At the beginning of your upkeep, put a night counter on this artifact. Then if it has eight or
//! more night counters on it, remove all of them and create eight colorless snow artifact tokens
//! named Replicated Ring with "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Replicating Ring
static REPLICATED_RING: CardDef = Token::ReplicatedRing
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

const NIGHT_COUNTERS: Amount = Amount::Counters(this(), CounterKind::Night);

pub static CARD: CardDef = Printed::ReplicatingRing
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(this(), CounterKind::Night, 1),
            if_then(
                Condition::Compare(NIGHT_COUNTERS, Comparison::AtLeast, Amount::Fixed(8)),
                &sequence(&[
                    Effect::Counters(CounterEffect::RemoveCounters {
                        objects: this(),
                        kind: Some(CounterKind::Night),
                        count: NIGHT_COUNTERS,
                        up_to: false,
                    }),
                    create_tokens(you(), &REPLICATED_RING, 8),
                ]),
            ),
        ])),
    ])
    .card()
    .creating(&[&REPLICATED_RING]);
