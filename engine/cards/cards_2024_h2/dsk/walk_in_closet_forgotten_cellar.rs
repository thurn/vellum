// Generated from the card store by `just card header`: notes go below the end marker.
//! Walk-In Closet {2}{G}
//! Enchantment — Room
//!
//! You may play lands from your graveyard.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Forgotten Cellar {3}{G}{G}
//! Enchantment — Room
//!
//! When you unlock this door, you may cast spells from your graveyard this turn, and if a card
//! would be put into your graveyard from anywhere this turn, exile it instead.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card would be put into your graveyard": a token is not a card, so it still goes there and
/// dies.
static YOUR_CARDS: Filter =
    Filter::All(&[Filter::Owned(&Players::You), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = room(&doors(
    Card::WalkInClosetForgottenCellar,
    &halves(
        Printed::WalkInCloset.abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        })]),
        Printed::ForgottenCellar.abilities(&[when_unlocked(&sequence(&[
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
        ]))]),
    ),
));
