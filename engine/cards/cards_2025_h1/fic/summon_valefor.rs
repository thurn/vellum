// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Valefor {4}{U}
//! Enchantment Creature — Saga Drake, 5/4
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Sonic Wings — Each opponent chooses a creature with the greatest mana value among creatures
//! they control. Return those creatures to their owners' hands.
//! II, III, IV — Tap up to one target creature and put a stun counter on it.
//! Flying
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GREATEST_MV_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::GreatestOfController(Stat::ManaValue, Types::CREATURE),
]);

pub static CARD: CardDef = Printed::SummonValefor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            Effect::Choice(ChoiceEffect::EachChoosesOwn {
                players: each_opponent(),
                among: GREATEST_MV_CREATURE,
            }),
            return_to_hand(those()),
        ])),
        Ability::chapters::<2, 4>()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Sonic Wings")])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
