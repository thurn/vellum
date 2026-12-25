// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Apprentice {R}{W}
//! Creature — Human Cleric, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, until end of turn, Spirit
//! creatures you control gain "{T}: This creature deals 1 damage to each opponent."
// End of the generated card header.
// Provisional (unread 36bde0cfcc19, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreholdApprentice
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::TAP).effect(&Effect::DealDamage {
        to: Recipients::Players(each_opponent()),
        amount: Amount::Fixed(1),
    })])
    .card();
