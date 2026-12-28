// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Guildmage {G/U}{G/U}
//! Creature — Elf Wizard, 2/2
//!
//! ({G/U} can be paid with either {G} or {U}.)
//! {1}{G}: Move a +1/+1 counter from target creature onto another target creature with the same
//! controller.
//! {1}{U}: Attach target Aura attached to a permanent to another permanent with the same
//! controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .targeting(&[
                TargetSpec::creature(),
                TargetSpec::creature().controlled_by_target(0),
            ])
            .effect(&move_counter(CounterKind::PlusOne, target(), nth_target(1))),
        Ability::activated(Cost::mana(mana("{1}{U}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&permanents(Filter::Any)),
            ])))
            .effect(&sequence(&[
                choose(
                    you(),
                    permanents_controlled_by(
                        &Players::ControllerOf(Objects::AttachedToOf(&target())),
                        Filter::All(&[
                            Filter::Not(&Filter::OneOf(&Objects::AttachedToOf(&target()))),
                            enchantable_by_all(&target()),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                attach(target(), those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUILDMAGE: &str = Card::SimicGuildmage;
    const HOLY: &str = Card::HolyStrength;
    /// A creature with protection from white, which Holy Strength can't enchant.
    const KNIGHT: &str = Card::BlackKnight;

    pub const SCENARIOS: &[Scenario] = &[
        // Only a creature of the first target's controller can take the counter.
        Scenario::new("Simic Guildmage moves a counter between one player's creatures")
            .battlefield(P0, &[GUILDMAGE, Card::Forest, Card::Forest])
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 2),
                    Permanent::new(Prop::GreenCreature),
                ],
            )
            .actions(&[
                ME.activates(GUILDMAGE, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.pt(Prop::Vanilla, 3, 2),
                THEM.pt(Prop::GreenCreature, 3, 3),
            ]),
        // The new host is one of the old host's controller's, and one that the Aura can enchant.
        // You control the Aura throughout.
        Scenario::new("Simic Guildmage moves an Aura among one player's permanents")
            .interaction(&[HOLY, KNIGHT])
            .battlefield(P0, &[GUILDMAGE, Card::Plains, Card::Island, Card::Island])
            .battlefield(
                P1,
                &[Prop::Vanilla, Prop::GreenCreature, Prop::Flier, KNIGHT],
            )
            .hand(P0, &[HOLY])
            .actions(&[
                ME.casts(HOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(GUILDMAGE, 1),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::GreenCreature),
                THEM.pt(Prop::GreenCreature, 3, 4),
                THEM.pt(Prop::Vanilla, 2, 1),
                ME.controls(HOLY, 1),
            ]),
        // Its old host's controller has nothing else that it can enchant.
        Scenario::new("Simic Guildmage leaves an Aura with no other host where it is")
            .interaction(&[HOLY, KNIGHT])
            .battlefield(P0, &[GUILDMAGE, Card::Plains, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::Vanilla, KNIGHT, Card::Swamp])
            .hand(P0, &[HOLY])
            .actions(&[
                ME.casts(HOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(GUILDMAGE, 1),
                Resolve,
                THEM.pt(Prop::Vanilla, 3, 3),
            ]),
    ];
}
