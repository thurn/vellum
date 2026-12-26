// Generated from the card store by `just card header`: notes go below the end marker.
//! Lier, Disciple of the Drowned {3}{U}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! Spells can't be countered.
//! Each instant and sorcery card in your graveyard has flashback. The flashback cost is equal to
//! that card's mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPELLS_CANT_BE_COUNTERED: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::Counter(Objects::All {
        zone: Zone::Stack,
        filter: Filter::Any,
    }),
    when: When::Never,
};

static FLASHBACK_FOR_MANA_COST: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        instant_or_sorcery(),
        yours(),
        Filter::InZone(Zone::Graveyard),
    ])),
    condition: None,
    modifications: &[Modification::GrantFlashback {
        cost: FlashbackCost::ItsManaCost,
    }],
};

pub static CARD: CardDef = Printed::LierDiscipleOfTheDrowned
    .abilities(&[
        Ability::rule_change(&SPELLS_CANT_BE_COUNTERED),
        Ability::static_ability(&FLASHBACK_FOR_MANA_COST),
    ])
    .card();
