// Generated from the card store by `just card header`: notes go below the end marker.
//! Tyranid Prime {1}{G}{U}
//! Creature — Tyranid, 0/4
//!
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
//! Synapse Creature — Other creatures you control have evolve.
// End of the generated card header.
// Provisional (unread d157ed70cd0f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TyranidPrime
    .abilities(&[
        Ability::evolve(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Synapse Creature")])
    .grants(&[Ability::evolve()])
    .card();
