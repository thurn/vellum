// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Koi {4}{U}{U}
//! Creature — Fish, 5/7
//!
//! Waterbend {3}: This creature can't be blocked this turn. (While paying a waterbend cost, you can
//! tap your artifacts and creatures to help. Each one pays for {1}.)
//! Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it,
//! put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantKoi
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::generic(3), &[CostPart::waterbend(3)])).effect(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(this()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Island)),
        ),
    ])
    .card();
