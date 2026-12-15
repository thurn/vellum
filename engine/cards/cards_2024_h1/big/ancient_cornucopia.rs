// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Cornucopia {2}{G}
//! Artifact
//!
//! Whenever you cast a spell that's one or more colors, you may gain 1 life for each of that
//! spell's colors. Do this only once each turn.
//! {T}: Add one mana of any color.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientCornucopia
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colored))
            .effect(&may(
                you(),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Times(1, &Amount::ColorsOf(Objects::TriggeredOn)),
                },
            ))
            .do_only_once_each_turn(),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CORNUCOPIA: &str = Card::AncientCornucopia;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "two-color spell gives 2 life and a second colored spell that turn does not trigger",
        )
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                CORNUCOPIA,
                Card::Plains,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
        )
        .hand(P0, &[Prop::GreenWhiteCreature, Prop::GreenCreature])
        .actions(&[
            ME.casts(Prop::GreenWhiteCreature),
            Resolve, // Cornucopia trigger resolves before the spell.
            ME.yes(),
            ME.life(22),
            Resolve, // Watchwolf resolves.
            ME.casts(Prop::GreenCreature),
            stack(1), // Only the creature spell on stack; Cornucopia did not trigger again.
            Resolve,
            ME.life(22),
        ]),
        Scenario::new("declining the first colored spell lets the second trigger")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    CORNUCOPIA,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Prop::GreenCreature, Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.no(),
                ME.life(20),
                Resolve,
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.yes(),
                ME.life(21),
                Resolve,
            ]),
        Scenario::new("colorless artifact spell does not trigger")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[CORNUCOPIA])
            .hand(P0, &[Prop::ColorlessCreature])
            .actions(&[
                ME.casts(Prop::ColorlessCreature),
                stack(1),
                Resolve,
                ME.life(20),
            ]),
        Scenario::new("countered spell still gives life from its last-known colors")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[CORNUCOPIA, Card::Plains, Card::Forest])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[Prop::GreenWhiteCreature])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(Prop::GreenWhiteCreature),
                THEM.casts(Prop::Instant),
                Resolve, // Counterspell resolves, countering Watchwolf.
                Resolve, // Cornucopia trigger resolves using Watchwolf's last-known colors.
                ME.yes(),
                ME.life(22),
            ]),
    ];
}
