// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Arena {4}{R}{R}
//! Creature — Human Wizard, 5/5
//!
//! {3}, {T}: Tap target creature you control and target creature of an opponent's choice they
//! control. Those creatures fight each other. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagusOfTheArena
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::This(CostAction::Tap)]))
            .targeting(&[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::creature_of_opponents_choice_they_control(),
            ])
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Tap(nth_target(1)),
                fight(target(), nth_target(1)),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGUS: &str = Card::MagusOfTheArena;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Magus of the Arena taps both creatures and has them fight")
            .battlefield(
                P0,
                &[MAGUS, Prop::GreenCreature, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                ME.activates(MAGUS, 0),
                ME.targets(MAGUS),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.controls(MAGUS, 1),
                THEM.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::Flier, 1),
            ]),
        Scenario::new("Magus of the Arena chooses which opponent picks in multiplayer")
            .seats(3)
            .battlefield(P0, &[MAGUS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Flier, Prop::GreenCreature])
            .actions(&[
                ME.activates(MAGUS, 0),
                ME.chooses_player(Player(P2)),
                Player(P2).targets(Prop::Flier),
                Resolve,
                ME.controls(MAGUS, 1),
                Player(P2).controls(Prop::Flier, 0),
                Player(P2).controls(Prop::GreenCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
    ];
}
