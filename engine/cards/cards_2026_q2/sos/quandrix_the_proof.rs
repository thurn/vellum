// Generated from the card store by `just card header`: notes go below the end marker.
//! Quandrix, the Proof {4}{G}{U}
//! Legendary Creature — Elder Dragon, 6/6
//!
//! Flying, trample
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Instant and sorcery spells you cast from your hand have cascade.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Instant and sorcery spells you cast from your hand have cascade."
static CASCADE_FROM_HAND: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantCastAbility {
        spells: Filter::All(&[instant_or_sorcery(), Filter::InZone(Zone::Hand)]),
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::QuandrixTheProof
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::cascade(), Ability::rule_change(&CASCADE_FROM_HAND)])
    .grants(&[Ability::cascade()])
    .card();
