// Generated from the card store by `just card header`: notes go below the end marker.
//! Glowcap Lantern {G}
//! Artifact — Equipment
//!
//! Equipped creature has "You may look at the top card of your library any time" and "Whenever this
//! creature attacks, it explores." (Reveal the top card of your library. Put that card into your
//! hand if it's a land. Otherwise, put a +1/+1 counter on that creature, then put the card back or
//! put it into your graveyard.)
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may look at the top card of your library any time."
static LOOK_AT_TOP: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::GlowcapLantern
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0), Modification::grant(1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[
        Ability::rule_change(&LOOK_AT_TOP),
        whenever_attacks(&Effect::Explore(this())),
    ])
    .card();
