// Generated from the card store by `just card header`: notes go below the end marker.
//! Glamer Spinners {4}{W/U}
//! Creature — Faerie Wizard, 2/4
//!
//! Flash
//! Flying
//! When this creature enters, attach all Auras enchanting target permanent to another permanent
//! with the same controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AURAS: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&target()),
]));

pub static CARD: CardDef = Printed::GlamerSpinners
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::Any))
        // With no Auras nothing would move, so nobody is asked where to.
        .effect(&if_then(
            Condition::Compare(Amount::Count(&AURAS), Comparison::AtLeast, Amount::Fixed(1)),
            &sequence(&[
                choose(
                    you(),
                    permanents_controlled_by(
                        &Players::ControllerOf(target()),
                        Filter::All(&[
                            Filter::Not(&Filter::OneOf(&target())),
                            enchantable_by_all(&AURAS),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                attach(AURAS, those()),
            ]),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPINNERS: &str = Card::GlamerSpinners;
    const HOLY: &str = Card::HolyStrength;
    const UNHOLY: &str = Card::UnholyStrength;
    /// A creature with protection from white, which Unholy Strength can enchant and Holy Strength
    /// can't.
    const KNIGHT: &str = Card::BlackKnight;
    const LANDS: [&str; 7] = [
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Swamp,
    ];

    /// You hold two Auras that go on a 2/1 creature before you cast Glamer Spinners.
    const fn two_auras(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[HOLY, UNHOLY, KNIGHT])
            .hand(P0, &[HOLY, UNHOLY, SPINNERS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling of 2008-05-01: the permanent "must be able to be enchanted by all the Auras
        // attached to the targeted permanent." Only the green creature and Glamer Spinners can take both.
        two_auras("Glamer Spinners offers only permanents that can take both Auras")
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    KNIGHT,
                    Prop::GreenCreature,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                ],
            )
            .actions(&[
                ME.casts(HOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(UNHOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 4),
                ME.casts(SPINNERS),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(SPINNERS),
                ME.pt(SPINNERS, 5, 7),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        // The same ruling: "If you can't choose a permanent that meets all those criteria, the
        // Auras won't move."
        two_auras("Glamer Spinners moves no Aura if no permanent can take them all")
            .battlefield(P0, &LANDS)
            .battlefield(P1, &[Prop::Vanilla, KNIGHT, Card::Island])
            .actions(&[
                // The Knight has protection from white, so Holy Strength has one legal target.
                ME.casts(HOLY),
                Resolve,
                ME.casts(UNHOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(SPINNERS),
                Resolve,
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.pt(Prop::Vanilla, 5, 4),
                THEM.pt(KNIGHT, 2, 2),
            ]),
    ];
}
