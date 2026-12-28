// Generated from the card store by `just card header`: notes go below the end marker.
//! Thanos, the Mad Titan {R}{W}{B}
//! Legendary Creature — Eternal Villain, 4/4
//!
//! Deathtouch, lifelink
//! Power-up — {C}{W}{U}{B}{R}{G}: Put two +1/+1 counters on Thanos. Choose odd or even. Destroy
//! each other creature with mana value of the chosen quality. (Activate each power-up ability only
//! once. Reduce the cost by his mana cost if he entered this turn. Zero is even.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThanosTheMadTitan
    .keywords(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    .abilities(&[Ability::activated(Cost::mana(mana("{C}{W}{U}{B}{R}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            choose_value(you(), ChosenKind::Parity),
            destroy(Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::Parity),
            ])))),
        ]))])
    .card();
