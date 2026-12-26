// Generated from the card store by `just card header`: notes go below the end marker.
//! Thieves' Tools {1}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a Treasure token. (It's an artifact with "{T}, Sacrifice this
//! token: Add one mana of any color.")
//! Equipped creature can't be blocked as long as its power is 3 or less.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(Objects::AttachedTo),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::ThievesTools
    .abilities(&[
        when_enters(&create_tokens(you(), &TREASURE, 1)),
        Ability::rule_change(&UNBLOCKABLE).only_if(&Condition::Is(
            Objects::AttachedTo,
            Filter::stat(Stat::Power, Comparison::AtMost, StatValue::Number(3)),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&TREASURE]);
