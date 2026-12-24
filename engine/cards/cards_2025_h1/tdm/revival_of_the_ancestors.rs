// Generated from the card store by `just card header`: notes go below the end marker.
//! Revival of the Ancestors {1}{W}{B}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create three 1/1 white Spirit creature tokens.
//! II — Distribute three +1/+1 counters among one, two, or three target creatures you control.
//! III — Creatures you control gain trample and lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Revival of the Ancestors
static SPIRIT: CardDef = Token::SpiritTokenW11.card();

pub static CARD: CardDef = Printed::RevivalOfTheAncestors
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &SPIRIT, 3)),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(creature_you_control()).range(1, 3))
            .effect(&distribute_counters(CounterKind::PlusOne, 3)),
        Ability::chapter(3).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::LIFELINK),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
