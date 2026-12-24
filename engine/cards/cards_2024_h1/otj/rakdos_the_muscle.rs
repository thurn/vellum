// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakdos, the Muscle {2}{B}{B}{R}
//! Legendary Creature — Demon Mercenary, 6/5
//!
//! Flying, trample
//! Whenever you sacrifice another creature, exile cards equal to its mana value from the top of
//! target player's library. Until your next end step, you may play those cards, and mana of any
//! type can be spent to cast those spells.
//! Sacrifice another creature: Rakdos gains indestructible until end of turn. Tap it. Activate only
//! once each turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::RakdosTheMuscle
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::sacrifices(
            Players::You,
            Subject::Another(creature()),
        ))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            exile(top_of_library_amount(
                &const { target_player() },
                &Amount::ManaValue(Objects::TriggeredOn),
            )),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played().any_mana(),
            ),
        ])),
        Ability::activated(Cost::part(
            &const { CostPart::sacrifice_another(creature()) },
        ))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ]))
        .once_each_turn(),
    ])
    .card();
