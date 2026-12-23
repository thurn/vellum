// Generated from the card store by `just card header`: notes go below the end marker.
//! Momo, Friendly Flier {W}
//! Legendary Creature — Lemur Bat Ally, 1/1
//!
//! Flying
//! The first non-Lemur creature spell with flying you cast during each of your turns costs {1} less
//! to cast.
//! Whenever another creature you control with flying enters, Momo gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The first non-Lemur creature spell with flying you cast ... costs {1} less to cast."
static FIRST_FLIER: RuleChange = RuleChange::nth_spell_costs(
    1,
    Players::You,
    Filter::All(&[
        Filter::Not(&Filter::Subtype(Subtype::Lemur)),
        creature(),
        Filter::Keywords(Keywords::FLYING),
    ]),
    SpellCost::Less(1),
);

/// "Whenever another creature you control with flying enters".
const FLIER_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        creature(),
        yours(),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::MomoFriendlyFlier
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&FIRST_FLIER).only_if(&Condition::TurnOf(Players::You)),
        Ability::triggered(&FLIER_ENTERS).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
