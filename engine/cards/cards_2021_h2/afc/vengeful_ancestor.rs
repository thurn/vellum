// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Ancestor {2}{R}{R}
//! Creature — Spirit Dragon, 3/4
//!
//! Flying
//! Whenever this creature enters or attacks, goad target creature. (Until your next turn, that
//! creature attacks each combat if able and attacks a player other than you if able.)
//! Whenever a goaded creature attacks, it deals 1 damage to its controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = goad(target());
static GOADED_CONTROLLER: Recipients = Recipients::Players(controller_of(that_card()));
const GOADED_CREATURE: Filter = Filter::All(&[creature(), Filter::Goaded]);
const GOADED_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(GOADED_CREATURE),
);

pub static CARD: CardDef = Printed::VengefulAncestor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(&GOADED_ATTACKS).effect(&damage_from(
            that_card(),
            &GOADED_CONTROLLER,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
