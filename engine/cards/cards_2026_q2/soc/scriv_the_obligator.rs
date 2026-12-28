// Generated from the card store by `just card header`: notes go below the end marker.
//! Scriv, the Obligator {2}{W}{B}
//! Legendary Creature — Inkling Bird, 2/3
//!
//! Flying, deathtouch
//! Whenever Scriv enters or attacks, create a white Aura enchantment token named Contract attached
//! to target creature an opponent controls. The token has enchant creature and "Whenever enchanted
//! creature attacks, it gets +2/+0 until end of turn if it's attacking one of your opponents.
//! Otherwise, its controller loses 2 life."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "If it's attacking one of your opponents", the Contract's controller's.
static RAID: Condition = Condition::Is(
    Objects::TriggeredOn,
    Filter::AttackingPlayer(&Players::EachOpponent),
);
static BOOST: Effect = modify(
    Objects::TriggeredOn,
    &[Modification::ModifyPt(2, 0)],
    Duration::EndOfTurn,
);
static DRAIN: Effect = lose_life(controller_of(Objects::AttachedTo), 2);
static CONTRACT: CardDef = Token::Contract
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::AttachedTo,
        ))
        .effect(&if_else(RAID, &BOOST, &DRAIN)),
    ])
    .card();

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::ScrivTheObligator
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&ENTERS_OR_ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::Keyword(&crate::tokens::create_role(
            &CONTRACT,
            target(),
        )))])
    .card()
    .creating(&[&CONTRACT]);
