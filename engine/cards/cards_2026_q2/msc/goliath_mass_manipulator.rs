// Generated from the card store by `just card header`: notes go below the end marker.
//! Goliath, Mass Manipulator {1}{G}
//! Legendary Creature — Human Scientist Hero, 2/2
//!
//! Reach (This creature can block creatures with flying.)
//! Power-up — {4}{G}: Put two +1/+1 counters on Goliath. Then draw a card for each creature you
//! control with power 4 or greater. (Activate each power-up ability only once. Reduce the cost by
//! his mana cost if he entered this turn.)
// End of the generated card header.
// Provisional (unread 6dca2d473c9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoliathMassManipulator
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_least(4),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
