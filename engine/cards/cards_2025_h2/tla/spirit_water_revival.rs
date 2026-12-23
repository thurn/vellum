// Generated from the card store by `just card header`: notes go below the end marker.
//! Spirit Water Revival {1}{U}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may waterbend {6}. (While paying a waterbend cost,
//! you can tap your artifacts and creatures to help. Each one pays for {1}.)
//! Draw two cards. If this spell's additional cost was paid, instead shuffle your graveyard into
//! your library, draw seven cards, and you have no maximum hand size for the rest of the game.
//! Exile Spirit Water Revival.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiritWaterRevival
    .casting(&[CastingOption::Additional {
        cost: ManaCost::generic(6),
        parts: &[CostPart::waterbend(6)],
    }])
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_else(
            Condition::Paid(CastingKind::Additional),
            &sequence(&[
                shuffle_into(you(), graveyard_of(&Players::You)),
                draw(you(), 7),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
                        when: When::AsUsual,
                    },
                    Duration::Indefinite,
                ),
            ]),
            &draw(you(), 2),
        ),
        exile(this()),
    ]))])
    .card();
