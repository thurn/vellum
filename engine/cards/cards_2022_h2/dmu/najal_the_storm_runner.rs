// Generated from the card store by `just card header`: notes go below the end marker.
//! Najal, the Storm Runner {2}{U}{U}{R}
//! Legendary Creature — Efreet Wizard, 5/4
//!
//! You may cast sorcery spells as though they had flash.
//! Whenever Najal attacks, you may pay {2}. If you do, when you next cast an instant or sorcery
//! spell this turn, copy it. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NajalTheStormRunner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::SORCERY)),
            when: When::AsInstant,
        }),
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &delay(2)),
        ])),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
