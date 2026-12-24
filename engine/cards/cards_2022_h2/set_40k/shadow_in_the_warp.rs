// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow in the Warp {1}{R}{G}
//! Enchantment
//!
//! The first creature spell you cast each turn costs {2} less to cast.
//! Whenever an opponent casts their first noncreature spell each turn, this enchantment deals 2
//! damage to that player.
// End of the generated card header.
// Provisional (unread 2eaf272d9c99, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowInTheWarp
    .abilities(&[
        Ability::rule_change(&RuleChange::nth_spell_costs(
            1,
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::Less(2),
        )),
        Ability::triggered(
            &Trigger::casts(Players::EachOpponent, noncreature())
                .numbered(CastNumber::ByCasterMatching(1)),
        )
        .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();
