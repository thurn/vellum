// Generated from the card store by `just card header`: notes go below the end marker.
//! Insist {G}
//! Sorcery
//!
//! The next creature spell you cast this turn can't be countered.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Insist
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
                    when: When::AsUsual,
                },
                cant_be_countered: true,
                enters_with: None,
            }),
        )),
        draw(you(), 1),
    ]))])
    .card();
