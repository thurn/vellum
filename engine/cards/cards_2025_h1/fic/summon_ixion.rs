// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Ixion {2}{W}
//! Enchantment Creature — Saga Unicorn, 3/3
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Aerospark — Exile target creature an opponent controls until this Saga leaves the
//! battlefield.
//! II, III — Put a +1/+1 counter on each of up to two target creatures you control. You gain 2
//! life.
//! First strike
// End of the generated card header.
// Provisional (unread 86a2b17628a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummonIxion
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
        Ability::chapters::<2, 3>()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .flavor_words(&[FlavorWord::new(0, "Aerospark")])
    .card();
