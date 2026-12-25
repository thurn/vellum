// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudthresher {2}{G}{G}{G}{G}
//! Creature — Elemental, 7/7
//!
//! Flash
//! Reach
//! When this creature enters, it deals 2 damage to each creature with flying and each player.
//! Evoke {2}{G}{G} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 44e222bc94c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cloudthresher
    .keywords(Keywords::FLASH.union(Keywords::REACH))
    .abilities(&[
        when_enters(&Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ])),
            ),
            amount: Amount::Fixed(2),
        }),
        Ability::evoke(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Evoke {
        cost: mana("{2}{G}{G}"),
        parts: &[],
    }])
    .card();
