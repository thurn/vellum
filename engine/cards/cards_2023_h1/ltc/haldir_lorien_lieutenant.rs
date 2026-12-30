// Generated from the card store by `just card header`: notes go below the end marker.
//! Haldir, Lórien Lieutenant {X}{G}
//! Legendary Creature — Elf Soldier, 0/0
//!
//! Haldir enters with X +1/+1 counters on it.
//! Vigilance
//! {5}{G}: Until end of turn, other Elves you control gain vigilance and get +1/+1 for each +1/+1
//! counter on Haldir.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ON_HALDIR: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);
const OTHER_ELVES: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Elf),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::HaldirLorienLieutenant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&modify(
            OTHER_ELVES,
            &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::plus_pt_by(&ON_HALDIR, &ON_HALDIR),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
