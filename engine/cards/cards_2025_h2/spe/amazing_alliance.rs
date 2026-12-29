// Generated from the card store by `just card header`: notes go below the end marker.
//! Amazing Alliance {1}{W}{W}
//! Enchantment
//!
//! Creatures you control get +1/+1.
//! Whenever you attack with one or more legendary creatures, you gain that much life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TRIGGER_1: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Types(Types::CREATURE),
    ]),
    Declared::at_least(1),
);

pub static CARD: CardDef = Printed::AmazingAlliance
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_1).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Carried,
        }),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALLIANCE: &str = Card::AmazingAlliance;
    const ZURGO: &str = Card::ZurgoBellstriker;
    const GARNET: &str = Card::GarnetPrincessOfAlexandria;
    const ASSAULT: &str = Card::RelentlessAssault;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Attacking with legendary creatures gains life equal to their count only")
            .interaction(&[ZURGO, GARNET])
            .battlefield(P0, &[ALLIANCE, ZURGO, GARNET, Prop::Vanilla])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Plains; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZURGO),
                ME.attacks_with(GARNET),
                ME.attacks_with(Prop::Vanilla),
                Action::order_trigger(P0, GARNET, 0),
                Resolve,
                ME.life(22),
            ]),
        Scenario::new("A second combat counts the new attack's legendary attackers")
            .interaction(&[ZURGO, ASSAULT])
            .battlefield(
                P0,
                &[
                    ALLIANCE,
                    ZURGO,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[ASSAULT])
            .library(P0, &[Card::Plains; 4])
            .library(P1, &[Card::Plains; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZURGO),
                Resolve,
                ME.life(21),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(ASSAULT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ZURGO),
                Resolve,
                ME.life(22),
            ]),
    ];
}
