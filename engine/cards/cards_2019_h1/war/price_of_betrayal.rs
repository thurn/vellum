// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Betrayal {B}
//! Sorcery
//!
//! Remove up to five counters from target artifact, creature, planeswalker, or opponent.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriceOfBetrayal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::PermanentOrOpponent,
            Filter::Types(
                Types::ARTIFACT
                    .union(Types::CREATURE)
                    .union(Types::PLANESWALKER),
            ),
        ))
        .effect(&sequence(&[
            remove_up_to_counters(target(), None, 5),
            Effect::Counters(CounterEffect::RemovePlayerCounters {
                player: target_player(),
                kind: None,
                count: Amount::Fixed(5),
                up_to: true,
            }),
        ]))])
    .card();
