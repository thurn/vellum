// Generated from the card store by `just card header`: notes go below the end marker.
//! Exocrine {X}{2}{R}
//! Creature — Tyranid, 2/2
//!
//! Ravenous (This creature enters with X +1/+1 counters on it. If X is 5 or more, draw a card when
//! it enters.)
//! Bio-plasmic Barrage — When this creature enters, it deals X damage to each player and each other
//! creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exocrine
    .abilities(&[
        Ability::RAVENOUS[0],
        Ability::RAVENOUS[1],
        when_enters(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            ),
            amount: Amount::X,
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(2, "Bio-plasmic Barrage")])
    .card();
