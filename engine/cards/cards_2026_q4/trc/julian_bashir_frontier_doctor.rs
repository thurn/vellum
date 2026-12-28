// Generated from the card store by `just card header`: notes go below the end marker.
//! Julian Bashir, Frontier Doctor {2}{W}
//! Legendary Creature — Human Doctor, 1/1
//!
//! Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on Julian Bashir.
//! Whenever Julian Bashir attacks, return target creature card with mana value X or less from your
//! graveyard to the battlefield, where X is Julian Bashir's power.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURNED: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
    yours(),
]));

pub static CARD: CardDef =
    Printed::JulianBashirFrontierDoctor
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
            Ability::triggered(&Trigger::ATTACKS)
                .target(&RETURNED)
                .effect(&return_to_battlefield(target())),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Julian Bashir returns a creature card no dearer than his power")
                .battlefield(P0, &[Card::JulianBashirFrontierDoctor])
                .graveyard(P0, &[Prop::ColorlessCreature, Prop::GreenWhiteCreature])
                .actions(&[
                    ME.attacks_with(Card::JulianBashirFrontierDoctor),
                    Resolve,
                    ME.controls(Prop::ColorlessCreature, 1),
                    ME.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                ]),
        ];
}
