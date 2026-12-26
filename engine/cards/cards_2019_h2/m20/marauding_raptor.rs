// Generated from the card store by `just card header`: notes go below the end marker.
//! Marauding Raptor {1}{R}
//! Creature — Dinosaur, 2/3
//!
//! Creature spells you cast cost {1} less to cast.
//! Whenever another creature you control enters, this creature deals 2 damage to it. If a Dinosaur
//! is dealt damage this way, this creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(creature_you_control()),
);

pub static CARD: CardDef = Printed::MaraudingRaptor
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Types(Types::CREATURE),
            SpellCost::Less(1),
        )),
        Ability::triggered(&ENTERS).effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(Objects::TriggeredOn),
                amount: Amount::Fixed(2),
            },
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Dinosaur)),
                &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
            ),
        ])),
    ])
    .card();
