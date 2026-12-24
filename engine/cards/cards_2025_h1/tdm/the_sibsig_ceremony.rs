// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sibsig Ceremony {B}{B}{B}
//! Legendary Enchantment
//!
//! Creature spells you cast cost {2} less to cast.
//! Whenever a creature you control enters, if you cast it, destroy that creature, then create a 2/2
//! black Zombie Druid creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Sibsig Ceremony
static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

pub static CARD: CardDef = Printed::TheSibsigCeremony
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            creature(),
            SpellCost::Less(2),
        )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
        ))
        .only_if(&Condition::Cast(Objects::TriggeredOn))
        .effect(&sequence(&[
            destroy(Objects::TriggeredOn),
            create_tokens(you(), &ZOMBIE_DRUID, 1),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE_DRUID]);
