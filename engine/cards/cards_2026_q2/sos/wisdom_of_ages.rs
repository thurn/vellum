// Generated from the card store by `just card header`: notes go below the end marker.
//! Wisdom of Ages {4}{U}{U}{U}
//! Sorcery
//!
//! Return all instant and sorcery cards from your graveyard to your hand. You have no maximum hand
//! size for the rest of the game.
//! Exile Wisdom of Ages.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_MAXIMUM: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WisdomOfAges
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(cards_in(Zone::Graveyard, &you(), instant_or_sorcery())),
        change_rule(&NO_MAXIMUM, Duration::Indefinite),
        exile(this()),
    ]))])
    .card();
