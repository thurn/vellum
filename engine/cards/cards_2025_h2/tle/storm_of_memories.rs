// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm of Memories {2}{R}{R}{R}
//! Sorcery
//!
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
//! Exile an instant or sorcery card with mana value 3 or less from your graveyard at random. You
//! may cast it without paying its mana cost. If that spell would be put into a graveyard, exile it
//! instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormOfMemories
    .abilities(&[
        Ability::storm(),
        Ability::spell().effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[
                    instant_or_sorcery(),
                    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
                ]),
            )),
            exile(those()),
            may_cast_on(you(), those(), &const { CastTerms::FREE.exiled_instead() }),
        ])),
    ])
    .card();
