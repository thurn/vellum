// Generated from the card store by `just card header`: notes go below the end marker.
//! Culvert Ambusher {3}{G}{G}
//! Creature — Wurm Horror, 4/5
//!
//! When this creature enters or is turned face up, target creature blocks this turn if able.
//! Disguise {4}{G} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature blocks this turn if able."
static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::CulvertAmbusher
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS.also(&Trigger::TURNED_FACE_UP))
            .target(&TargetSpec::creature())
            .effect(&change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn)),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{G}")))])
    .card();
