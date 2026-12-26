// Generated from the card store by `just card header`: notes go below the end marker.
//! The Reality Chip {1}{U}
//! Legendary Artifact Creature — Equipment Jellyfish, 0/4
//!
//! You may look at the top card of your library any time.
//! As long as The Reality Chip is attached to a creature, you may play lands and cast spells from
//! the top of your library.
//! Reconfigure {2}{U} ({2}{U}: Attach to target creature you control; or unattach from a creature.
//! Reconfigure only as a sorcery. While attached, this isn't a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as The Reality Chip is attached to a creature".
static ATTACHED: Condition = Condition::Is(Objects::AttachedTo, creature());

pub static CARD: CardDef = Printed::TheRealityChip
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        })
        .only_if(&ATTACHED),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&ATTACHED)
        .in_paragraph_before(),
        Ability::reconfigure_attach(mana("{2}{U}")),
        Ability::reconfigure_unattach(mana("{2}{U}")),
    ])
    .card();
