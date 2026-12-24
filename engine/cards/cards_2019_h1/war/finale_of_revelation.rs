// Generated from the card store by `just card header`: notes go below the end marker.
//! Finale of Revelation {X}{U}{U}
//! Sorcery
//!
//! Draw X cards. If X is 10 or more, instead shuffle your graveyard into your library, draw X
//! cards, untap up to five lands, and you have no maximum hand size for the rest of the game.
//! Exile Finale of Revelation.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAW_X: Effect = Effect::Draw {
    player: Players::You,
    count: Amount::X,
};

pub static CARD: CardDef = Printed::FinaleOfRevelation
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_else(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(10)),
            &sequence(&[
                shuffle_into(you(), graveyard_of(&Players::You)),
                DRAW_X,
                untap_up_to(you(), 5, permanents(land())),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                        when: When::AsUsual,
                    },
                    Duration::Indefinite,
                ),
            ]),
            &DRAW_X,
        ),
        exile(this()),
    ]))])
    .card();
