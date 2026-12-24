// Generated from the card store by `just card header`: notes go below the end marker.
//! She-Hulk, Jade Defender {3}{G}
//! Legendary Creature — Gamma Hero, 4/4
//!
//! Reach, trample
//! Power-up — {4}{G}{G}: Destroy up to one target artifact or enchantment. Put a +1/+1 counter on
//! She-Hulk. (Activate each power-up ability only once. Reduce the cost by her mana cost if she
//! entered this turn.)
// End of the generated card header.
// Provisional (unread c28648bedd61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheHulkJadeDefender
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}{G}")))
        .power_up()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            add_counters(this(), CounterKind::PlusOne, 1),
        ]))])
    .card();
