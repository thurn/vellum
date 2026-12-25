// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensia Masquerade {2}{R}
//! Enchantment
//!
//! Attacking creatures you control have first strike.
//! Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it.
//! Madness {2}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread e0fa7f6b9275, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::StensiaMasquerade
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Vampire),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&add_counters(that_card(), CounterKind::PlusOne, 1)),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{2}{R}"))])
    .card();
