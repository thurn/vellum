// Generated from the card store by `just card header`: notes go below the end marker.
//! Wizards of Thay {3}{U}
//! Creature — Human Wizard, 3/3
//!
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
//! Instant and sorcery spells you cast cost {1} less to cast.
//! You may cast sorcery spells as though they had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WizardsOfThay
    .abilities(&[
        Ability::myriad(),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            SpellCost::Less(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::SORCERY)),
            when: When::AsInstant,
        }),
    ])
    .card();
