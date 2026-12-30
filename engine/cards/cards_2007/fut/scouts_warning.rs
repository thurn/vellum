// Generated from the card store by `just card header`: notes go below the end marker.
//! Scout's Warning {W}
//! Instant
//!
//! The next creature card you play this turn can be played as though it had flash.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScoutsWarning
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(NextSpellFlash {
                players: you(),
                flash: &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
                    when: When::AsInstant,
                },
                cant_be_countered: false,
                enters_with: None,
            }),
        )),
        draw(you(), 1),
    ]))])
    .card();
