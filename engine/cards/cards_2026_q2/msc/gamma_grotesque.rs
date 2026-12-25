// Generated from the card store by `just card header`: notes go below the end marker.
//! Gamma Grotesque {2}{G}
//! Creature — Gamma Horror Villain, 3/3
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! Power-up — {4}{G}{G}: Put three +1/+1 counters on this creature. Then draw a card for each
//! creature you control with a counter on it. (Activate each power-up ability only once. Reduce the
//! cost by its mana cost if it entered this turn.)
// End of the generated card header.
// Provisional (unread 23aa36988478, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GammaGrotesque
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{G}{G}")))
        .power_up()
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 3),
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_any_counter(),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
