// Generated from the card store by `just card header`: notes go below the end marker.
//! Conduit of Worlds {2}{G}{G}
//! Artifact
//!
//! You may play lands from your graveyard.
//! {T}: Choose target nonland permanent card in your graveyard. If you haven't cast a spell this
//! turn, you may cast that card. If you do, you can't cast additional spells this turn. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You can't cast additional spells this turn."
const NO_MORE_SPELLS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastSpells(Filter::Any),
    when: When::Never,
};

pub static CARD: CardDef = Printed::ConduitOfWorlds
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    nonland(),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&if_then(
                Condition::Compare(
                    Amount::SpellsCast(Players::You),
                    Comparison::AtMost,
                    Amount::Fixed(0),
                ),
                &sequence(&[
                    may_cast_on(you(), target(), &CastTerms::PLAIN),
                    if_then(
                        if_you_do(),
                        &change_rule(&NO_MORE_SPELLS, Duration::EndOfTurn),
                    ),
                ]),
            )),
    ])
    .card();
