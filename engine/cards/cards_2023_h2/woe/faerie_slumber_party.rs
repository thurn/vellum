// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Slumber Party {4}{U}{U}
//! Sorcery
//!
//! Return all creatures to their owners' hands. For each opponent who controlled a creature
//! returned this way, you create two 1/1 blue Faerie creature tokens with flying and "This token
//! can block only creatures with flying."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Faerie Slumber Party
static FAERIE: CardDef = Token::FaerieToken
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

static OPPONENTS_WHO_CONTROLLED_ONE: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::AnyWasControlledBy(Objects::Those, &Players::You),
);

pub static CARD: CardDef = Printed::FaerieSlumberParty
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(creature())),
        Effect::CreateTokens {
            player: you(),
            token: &FAERIE,
            count: Amount::Times(2, &OPPONENTS_WHO_CONTROLLED_ONE),
            arrival: Arrival::NONE,
        },
    ]))])
    .card()
    .creating(&[&FAERIE]);
