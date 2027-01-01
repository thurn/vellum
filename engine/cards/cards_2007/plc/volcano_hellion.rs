// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcano Hellion {2}{R}{R}
//! Creature — Hellion, 6/5
//!
//! This creature has echo {X}, where X is your life total. (At the beginning of your upkeep, if
//! this came under your control since the beginning of your last upkeep, sacrifice it unless you
//! pay its echo cost.)
//! When this creature enters, it deals an amount of damage of your choice to you and target
//! creature. The damage can't be prevented.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOSEN: Amount = Amount::ChosenNumber;

pub static CARD: CardDef = Printed::VolcanoHellion
    .abilities(&[
        Ability::echo_cost(Cost::part(&CostPart::GenericFor(&Amount::Life(
            Players::You,
        )))),
        when_enters(&sequence(&[
            choose_value(you(), ChosenKind::ANY_NUMBER),
            Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                to: Recipients::Both(Players::You, target()),
                amount: CHOSEN,
            }),
        ]))
        .target(&TargetSpec::creature()),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Deals chosen damage to you and target creature, then sacrificed to echo")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::VolcanoHellion])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(Card::VolcanoHellion),
                Resolve,
                ME.targets(BEARS),
                Resolve,
                ME.chooses_number(2),
                ME.life(18),
                THEM.has(Zone::Graveyard, BEARS, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.has(Zone::Graveyard, Card::VolcanoHellion, 1),
            ]),
        Scenario::new("Zero damage may be chosen on entry")
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::VolcanoHellion])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(Card::VolcanoHellion),
                Resolve,
                ME.targets(BEARS),
                Resolve,
                ME.chooses_number(0),
                ME.life(20),
                THEM.controls(BEARS, 1),
            ]),
        Scenario::new("Echo cost equals your life total when the trigger resolves")
            .life(P0, 5)
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[Card::VolcanoHellion])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(Card::VolcanoHellion),
                Resolve,
                ME.targets(BEARS),
                Resolve,
                ME.chooses_number(2),
                ME.life(3),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(Card::VolcanoHellion, 1),
            ]),
    ];
}
