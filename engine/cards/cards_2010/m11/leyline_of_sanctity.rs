// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Sanctity {2}{W}{W}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! You have hexproof. (You can't be the target of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LeylineOfSanctity
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
    ])
    .card();
