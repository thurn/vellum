// Generated from the card store by `just card header`: notes go below the end marker.
//! Hazezon, Shaper of Sand {R}{G}{W}
//! Legendary Creature — Human Warrior, 3/3
//!
//! Desertwalk (This creature can't be blocked as long as defending player controls a Desert.)
//! You may play Desert lands from your graveyard.
//! Whenever a Desert you control enters, create two 1/1 red, green, and white Sand Warrior creature
//! tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DESERT_LAND: Filter = Filter::All(&[land(), Filter::Subtype(Subtype::Desert)]);

static SAND_WARRIOR: CardDef = Token::SandWarriorToken.card();

pub static CARD: CardDef = Printed::HazezonShaperOfSand
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::DefendingPlayerControls(&DESERT_LAND),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayMatchingLandsFrom {
                zone: Zone::Graveyard,
                lands: Filter::Subtype(Subtype::Desert),
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Desert), yours()])),
        ))
        .effect(&create_tokens(you(), &SAND_WARRIOR, 2)),
    ])
    .card()
    .creating(&[&SAND_WARRIOR]);
