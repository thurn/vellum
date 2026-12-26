// Generated from the card store by `just card header`: notes go below the end marker.
//! Djinn of Wishes {3}{U}{U}
//! Creature — Djinn, 4/4
//!
//! Flying
//! This creature enters with three wish counters on it.
//! {2}{U}{U}, Remove a wish counter from this creature: Reveal the top card of your library. You
//! may play that card without paying its mana cost. If you don't, exile it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjinnOfWishes
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Wish,
            &Amount::Fixed(3),
        )),
        Ability::activated(Cost::of(
            mana("{2}{U}{U}"),
            &[CostPart::remove(CounterKind::Wish)],
        ))
        .effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            may_play_free(you(), those()),
            if_then(
                Condition::Not(&Condition::Did),
                &exile(top_of_library(&Players::You, 1)),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
