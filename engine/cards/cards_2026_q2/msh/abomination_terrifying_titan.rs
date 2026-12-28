// Generated from the card store by `just card header`: notes go below the end marker.
//! Abomination, Terrifying Titan {3}{R/G}
//! Legendary Creature — Gamma Villain, 4/4
//!
//! Trample
//! Power-up — {5}{R/G}{R/G}: Put a +1/+1 counter on Abomination. He fights up to one target
//! creature an opponent controls. (Activate each power-up ability only once. Reduce the cost by his
//! mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbominationTerrifyingTitan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::mana(mana("{R/G}{R/G}{5}")))
        .power_up()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            fight(this(), target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
