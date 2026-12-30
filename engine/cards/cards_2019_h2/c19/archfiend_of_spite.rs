// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend of Spite {5}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! Whenever a source an opponent controls deals damage to this creature, that source's controller
//! loses that much life unless they sacrifice that many permanents of their choice.
//! Madness {3}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The source's controller is read as the ability resolves, as the source last existed.
const ITS_CONTROLLER: Players = Players::ControllerOf(Objects::TriggeredOn);

pub static CARD: CardDef = Printed::ArchfiendOfSpite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::is_dealt_damage_by_each_source(
            vellum_card::Subject::This,
            false,
        ))
        .triggers_while(&Condition::Is(
            Objects::TriggeredOn,
            Filter::Whose(&Players::EachOpponent),
        ))
        .effect(&Effect::Choice(ChoiceEffect::UnlessSacrifices {
            player: ITS_CONTROLLER,
            count: Amount::Carried,
            filter: Filter::Any,
            otherwise: &Effect::LoseLife {
                player: ITS_CONTROLLER,
                amount: Amount::Carried,
            },
        })),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{3}{B}{B}"))])
    .card();
