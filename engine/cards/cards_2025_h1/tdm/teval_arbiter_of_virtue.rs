// Generated from the card store by `just card header`: notes go below the end marker.
//! Teval, Arbiter of Virtue {2}{B}{G}{U}
//! Legendary Creature — Spirit Dragon, 6/6
//!
//! Flying, lifelink
//! Spells you cast have delve. (Each card you exile from your graveyard while casting those spells
//! pays for {1}.)
//! Whenever you cast a spell, you lose life equal to its mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells you cast have delve."
static DELVE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantPayment {
        spells: Filter::Any,
        keyword: Keywords::DELVE,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::TevalArbiterOfVirtue
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::rule_change(&DELVE),
        Ability::triggered(&Trigger::casts(you(), Filter::Any))
            .effect(&Effect::LoseLife {
                player: you(),
                amount: Amount::ManaValue(Objects::TriggeredOn),
            }),
    ])
    .card();
