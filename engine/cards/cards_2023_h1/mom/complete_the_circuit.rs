// Generated from the card store by `just card header`: notes go below the end marker.
//! Complete the Circuit {5}{U}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! You may cast sorcery spells this turn as though they had flash.
//! When you next cast an instant or sorcery spell this turn, copy that spell twice. You may choose
//! new targets for the copies.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CompleteTheCircuit
    .keywords(Keywords::CONVOKE)
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Types(Types::SORCERY)),
                    when: When::AsInstant,
                },
                Duration::EndOfTurn,
            ),
            delay(1),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2))),
    ])
    .card();
