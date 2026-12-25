// Generated from the card store by `just card header`: notes go below the end marker.
//! Laelia, the Blade Reforged {2}{R}
//! Legendary Creature — Spirit Warrior, 2/2
//!
//! Haste
//! Whenever Laelia attacks, exile the top card of your library. You may play that card this turn.
//! Whenever one or more cards are put into exile from your library and/or your graveyard, put a
//! +1/+1 counter on Laelia.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaeliaTheBladeReforged
    .keywords(Keywords::HASTE)
    .abilities(&[
        whenever_attacks(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::triggered(
            &Trigger::put_into_exile(ZoneSet::LIBRARY.union(ZoneSet::GRAVEYARD), Filter::Any)
                .whose(Players::You),
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
