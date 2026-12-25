// Generated from the card store by `just card header`: notes go below the end marker.
//! Marang River Prowler {2}{U}
//! Creature — Human Rogue, 2/1
//!
//! This creature can't block and can't be blocked.
//! You may cast this card from your graveyard as long as you control a black or green permanent.
// End of the generated card header.
// Provisional (unread c1292183b81d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarangRiverProwler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[Filter::Colors(Colors::BLACK), Filter::Colors(Colors::GREEN)]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
