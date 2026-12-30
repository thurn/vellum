// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittering Cicada {3}
//! Creature — Insect, 2/2
//!
//! Flash
//! You may cast colorless spells as though they had flash.
//! Whenever you cast a colorless spell, until end of turn, this creature gains trample and gets
//! +X/+X, where X is that spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkitteringCicada
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Colorless),
            when: When::AsInstant,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colorless))
            .where_x()
            .effect(&modify(
                this(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::ManaValue(Objects::TriggeredOn),
                        &Amount::ManaValue(Objects::TriggeredOn),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1)
        .with_duration_first()
        .joined(&[Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .card();
