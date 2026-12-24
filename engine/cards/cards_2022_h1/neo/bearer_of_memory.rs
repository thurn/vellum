// Generated from the card store by `just card header`: notes go below the end marker.
//! Bearer of Memory {2}{G}
//! Enchantment Creature — Human Monk, 3/2
//!
//! {5}{G}: Put a +1/+1 counter on target enchantment creature. It gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 05cbf4cec1ff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BearerOfMemory
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
