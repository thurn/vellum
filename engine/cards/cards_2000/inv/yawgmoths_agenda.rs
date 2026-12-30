// Generated from the card store by `just card header`: notes go below the end marker.
//! Yawgmoth's Agenda {3}{B}{B}
//! Enchantment
//!
//! You can't cast more than one spell each turn.
//! You may play lands and cast spells from your graveyard.
//! If a card would be put into your graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card would be put into your graveyard": a token is not a card, so it still goes there.
static YOUR_CARDS: Filter =
    Filter::All(&[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = Printed::YawgmothsAgenda
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpellCap {
                spells: Filter::Any,
                limit: 1,
            },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromGraveyard {
                spells: Filter::Any,
                parts: &[],
                enters_with: None,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::replacing(&Replacement::put_into(
            &YOUR_CARDS,
            Zone::Graveyard,
            Zone::Exile,
        )),
    ])
    .card();
