// Generated from the card store by `just card header`: notes go below the end marker.
//! She-Hulk, Attorney-at-Law {2}{G/W}
//! Legendary Creature — Gamma Advisor Hero, 3/3
//!
//! Vigilance
//! Power-up — {6}{G/W}: Put a +1/+1 counter on She-Hulk. Then double the number of +1/+1 counters
//! on each creature you control. (Activate each power-up ability only once. Reduce the cost by her
//! mana cost if she entered this turn.)
// End of the generated card header.
// Provisional (unread a90d4f282859, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SheHulkAttorneyAtLaw
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{G/W}{6}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            double_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
