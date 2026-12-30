// Generated from the card store by `just card header`: notes go below the end marker.
//! Tesak, Judith's Hellhound {3}{R}
//! Legendary Creature — Elemental Dog, 3/3
//!
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
//! Other Dogs you control have unleash.
//! Creatures you control with counters on them have haste.
//! Whenever Tesak attacks, add {R} for each attacking creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TesakJudithsHellhound
    .abilities(&[
        Ability::UNLEASH[0],
        Ability::UNLEASH[1],
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dog),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                with_any_counter(),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        whenever_attacks(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ]))),
        )),
    ])
    .grants(&Ability::UNLEASH)
    .card();
