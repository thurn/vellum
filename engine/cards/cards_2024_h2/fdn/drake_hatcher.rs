// Generated from the card store by `just card header`: notes go below the end marker.
//! Drake Hatcher {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! Vigilance, prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of
//! turn.)
//! Whenever this creature deals combat damage to a player, put that many incubation counters on it.
//! Remove three incubation counters from this creature: Create a 2/2 blue Drake creature token with
//! flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static DRAKE: CardDef = Token::DrakeToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DrakeHatcher
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Incubation,
                count: Amount::Carried,
            },
        ),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Incubation,
            3,
        )]))
        .effect(&create_tokens(you(), &DRAKE, 1)),
    ])
    .card()
    .creating(&[&DRAKE]);
