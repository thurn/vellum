// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoraline, Cosmos Caller {1}{W}{B}
//! Legendary Creature — Bat Cleric, 3/3
//!
//! Flying, vigilance
//! Whenever a Bat you control attacks, you gain 1 life.
//! Whenever Zoraline enters or attacks, you may pay {W}{B} and 2 life. When you do, return target
//! nonland permanent card with mana value 3 or less from your graveyard to the battlefield with a
//! finality counter on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BAT_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[Filter::Subtype(Subtype::Bat), yours()])),
);
static ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

pub static CARD: CardDef = Printed::ZoralineCosmosCaller
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&BAT_ATTACKS).effect(&gain_life(you(), 1)),
        Ability::triggered(&ENTERS_OR_ATTACKS).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(mana("{W}{B}"), &[CostPart::Life(2)])),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                nonland(),
                Filter::Types(Types::PERMANENT),
                yours(),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
            ])))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
            })),
    ])
    .card();
