// Generated from the card store by `just card header`: notes go below the end marker.
//! Abeyance {1}{W}
//! Instant
//!
//! Until end of turn, target player can't cast instant or sorcery spells, and that player can't
//! activate abilities that aren't mana abilities.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target player can't cast instant or sorcery spells."
const NO_SPELLS: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::CastSpells(instant_or_sorcery()),
    when: When::Never,
};

/// "That player can't activate abilities that aren't mana abilities."
const NO_ABILITIES: RuleChange = RuleChange {
    players: target_player(),
    what: Governed::ActivateAbilities {
        sources: AbilitySources::Any,
        mana_abilities: false,
    },
    when: When::Never,
};

pub static CARD: CardDef = Printed::Abeyance
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            change_rule(&NO_SPELLS, Duration::EndOfTurn),
            change_rule(&NO_ABILITIES, Duration::EndOfTurn),
            draw(you(), 1),
        ]))])
    .card();
