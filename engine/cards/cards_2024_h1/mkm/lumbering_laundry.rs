// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Laundry {5}
//! Artifact Creature — Golem, 4/5
//!
//! {2}: Until end of turn, you may look at face-down creatures you don't control any time.
//! Disguise {5} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it
//! face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may look at face-down creatures you don't control any time."
static LOOK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::LumberingLaundry
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .effect(&change_rule(&LOOK, Duration::EndOfTurn))])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{5}")))])
    .card();
