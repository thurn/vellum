// Generated from the card store by `just card header`: notes go below the end marker.
//! Conspicuous Snoop {R}{R}
//! Creature — Goblin Rogue, 2/2
//!
//! Play with the top card of your library revealed.
//! You may cast Goblin spells from the top of your library.
//! As long as the top card of your library is a Goblin card, this creature has all activated
//! abilities of that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GOBLIN: Filter = Filter::Subtype(Subtype::Goblin);

/// "All activated abilities of that card", the top card of your library if it is a Goblin card.
static TOP_GOBLIN: Lent = Lent {
    from: LentFrom::LibraryTop(GOBLIN),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::ConspicuousSnoop
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: GOBLIN,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&TOP_GOBLIN)],
        }),
    ])
    .card();
