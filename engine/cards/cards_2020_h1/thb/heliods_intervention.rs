// Generated from the card store by `just card header`: notes go below the end marker.
//! Heliod's Intervention {X}{W}{W}
//! Instant
//!
//! Choose one —
//! • Destroy X target artifacts and/or enchantments.
//! • Target player gains twice X life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeliodsIntervention
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            )],
        ),
        Mode::new(
            &Effect::GainLife {
                player: target_player(),
                amount: Amount::Times(2, &Amount::X),
            },
            &[TargetSpec::player()],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INTERVENTION: &str = Card::HeliodsIntervention;
    const FIVE_LANDS: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Plains; 5])
        .hand(P0, &[INTERVENTION]);

    pub const SCENARIOS: &[Scenario] = &[
        // Five lands would pay for an X of 3, but there are only two targets, so X is 0, 1 or 2.
        FIVE_LANDS
            .titled("Heliod's Intervention can't destroy more permanents than there are")
            .interaction(&[Card::GloriousAnthem])
            .battlefield(P1, &[Prop::Equipment, Card::GloriousAnthem, Prop::Vanilla])
            .actions(&[
                ME.casts(INTERVENTION),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.targets(Prop::Equipment),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Equipment, 1),
                THEM.has(Zone::Graveyard, Card::GloriousAnthem, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        // The number of targets limits only the first mode.
        FIVE_LANDS
            .titled("Heliod's Intervention for X=3 has a player gain 6 life")
            .battlefield(P1, &[Prop::Equipment])
            .actions(&[
                ME.casts(INTERVENTION),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.x(3),
                ME.targets_player(ME),
                Resolve,
                ME.life(26),
                THEM.controls(Prop::Equipment, 1),
            ]),
    ];
}
