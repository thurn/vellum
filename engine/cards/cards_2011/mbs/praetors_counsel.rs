// Generated from the card store by `just card header`: notes go below the end marker.
//! Praetor's Counsel {5}{G}{G}{G}
//! Sorcery
//!
//! Return all cards from your graveyard to your hand. Exile Praetor's Counsel. You have no maximum
//! hand size for the rest of the game.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NO_MAXIMUM: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::PraetorsCounsel
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(graveyard_of(&Players::You)),
        exile(this()),
        change_rule(&NO_MAXIMUM, Duration::Indefinite),
    ]))])
    .card();
