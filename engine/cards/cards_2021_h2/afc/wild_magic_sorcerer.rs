// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild-Magic Sorcerer {3}{R}
//! Creature — Orc Shaman Sorcerer, 4/3
//!
//! The first spell you cast from exile each turn has cascade. (When you cast your first spell from
//! exile, exile cards from the top of your library until you exile a nonland card that costs less.
//! You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random
//! order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FIRST_FROM_EXILE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantFirstCastAbility {
        spells: Filter::InZone(Zone::Exile),
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::WildMagicSorcerer
    .abilities(&[Ability::rule_change(&FIRST_FROM_EXILE)])
    .grants(&[Ability::cascade()])
    .card();
