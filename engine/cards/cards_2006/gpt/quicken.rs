// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicken {U}
//! Instant
//!
//! The next sorcery spell you cast this turn can be cast as though it had flash. (It can be cast
//! any time you could cast an instant.)
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Quicken
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::SORCERY)),
                    when: When::AsInstant,
                },
                cant_be_countered: false,
                enters_with: None,
            }),
        )),
        draw(you(), 1),
    ]))])
    .card();
