// Generated from the card store by `just card header`: notes go below the end marker.
//! Ominous Roost {2}{U}
//! Enchantment
//!
//! When this enchantment enters and whenever you cast a spell from your graveyard, create a 1/1
//! blue Bird creature token with flying and "This token can block only creatures with flying."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ominous Roost
static BIRD: CardDef = Token::BirdToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BlocksOnly {
            blockers: Objects::This,
            attackers: &Filter::Keywords(Keywords::FLYING),
        },
        when: When::AsUsual,
    })])
    .card();
const EVENT_TRIGGER_1: Trigger =
    const { Trigger::casts_from(Players::You, Filter::Owned(&Players::You), Zone::Graveyard) };
const EVENT_TRIGGER_2: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_1);

pub static CARD: CardDef = Printed::OminousRoost
    .abilities(&[Ability::triggered(&EVENT_TRIGGER_2).effect(&create_tokens(you(), &BIRD, 1))])
    .card()
    .creating(&[&BIRD]);
