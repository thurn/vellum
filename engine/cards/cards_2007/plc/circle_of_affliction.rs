// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Affliction {1}{B}
//! Enchantment
//!
//! As this enchantment enters, choose a color.
//! Whenever a source of the chosen color deals damage to you, you may pay {1}. If you do, target
//! player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You may pay {1}. If you do, target player loses 1 life and you gain 1 life."
static DRAIN: Effect = sequence(&[
    may_pay(you(), mana("{1}")),
    if_then(
        if_you_do(),
        &sequence(&[lose_life(target_player(), 1), gain_life(you(), 1)]),
    ),
]);

pub static CARD: CardDef = Printed::CircleOfAffliction
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
        Ability::triggered(&Trigger::deals_damage_to(
            vellum_card::Subject::A(Filter::Chosen(ChosenKind::Color)),
            Players::You,
            false,
        ))
        .target(&TargetSpec::player())
        .effect(&DRAIN),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CIRCLE: &str = Card::CircleOfAffliction;
    const BOLT: &str = Card::LightningBolt;
    const FANATIC: &str = Card::MoggFanatic;

    /// P0 can cast the Circle and pay {1} once. P1 has a red instant and a red creature that can
    /// each deal damage to them.
    const RED_SOURCES: Scenario = Scenario::setup()
        .interaction(&[BOLT, FANATIC])
        .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P0, &[CIRCLE])
        .battlefield(P1, &[Card::Mountain, FANATIC])
        .hand(P1, &[BOLT]);

    pub const SCENARIOS: &[Scenario] = &[
        RED_SOURCES
            .titled("A spell of the chosen color that damages you drains the target for {1}")
            .actions(&[
                ME.casts(CIRCLE),
                Resolve,
                ME.chooses_color(Colors::RED),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.life(18),
                THEM.life(19),
            ]),
        // The Fanatic is in the graveyard as it deals the damage, so its color is read from its
        // last-known information.
        RED_SOURCES
            .titled("A sacrificed creature of the chosen color is still the source")
            .actions(&[
                ME.casts(CIRCLE),
                Resolve,
                ME.chooses_color(Colors::RED),
                THEM.activates(FANATIC, 0),
                THEM.targets_player(ME),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                ME.yes(),
                ME.life(20),
                THEM.life(19),
            ]),
        RED_SOURCES
            .titled("A source of another color does not trigger it")
            .actions(&[
                ME.casts(CIRCLE),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                THEM.activates(FANATIC, 0),
                THEM.targets_player(ME),
                Resolve,
                stack(0),
                ME.life(19),
            ]),
    ];
}
