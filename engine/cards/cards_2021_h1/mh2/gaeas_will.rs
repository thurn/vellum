// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaea's Will
//! Sorcery
//!
//! Suspend 4—{G}
//! Until end of turn, you may play lands and cast spells from your graveyard.
//! If a card would be put into your graveyard from anywhere this turn, exile that card instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card would be put into your graveyard": a token is not a card, so it still goes there.
static YOUR_CARDS: Filter =
    Filter::All(&[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = Printed::GaeasWill
    .abilities(&[
        Ability::suspend(4, mana("{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::PlayLandsFrom(Zone::Graveyard),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::CastFromGraveyard {
                        spells: Filter::Any,
                        parts: &[],
                        enters_with: None,
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
            replace_until(
                &Replacement::put_into(&YOUR_CARDS, Zone::Graveyard, Zone::Exile),
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
