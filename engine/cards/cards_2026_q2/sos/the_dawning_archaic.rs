// Generated from the card store by `just card header`: notes go below the end marker.
//! The Dawning Archaic {10}
//! Legendary Creature — Avatar, 7/7
//!
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
//! Reach
//! Whenever The Dawning Archaic attacks, you may cast target instant or sorcery card from your
//! graveyard without paying its mana cost. If that spell would be put into your graveyard, exile it
//! instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDawningArchaic
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            ))),
        ))
        .on_the_stack(),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::FREE.exiled_instead() },
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::It),
        (2, Reference::That(ReferenceNoun::Spell)),
        (3, Reference::It),
    ])])
    .card();
