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
        Scenario::new("Glamer Spinners moves Feral Invocation from Memnite to another creature")
            .interaction(&[Card::FeralInvocation, Card::KrakenHatchling, Card::Memnite])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Island; 5])
            .hand(P0, &[Card::GlamerSpinners])
            .library(P0, &[Card::Island; 20])
            .battlefield(
                P1,
                &[
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Memnite,
                    Card::KrakenHatchling,
                ],
            )
            .hand(P1, &[Card::FeralInvocation])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::cast(P1, Card::FeralInvocation),
                Action::choose(P1, DecisionKind::Target, Card::Memnite),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::Memnite,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::GlamerSpinners),
                Action::choose(P0, DecisionKind::Target, Card::Memnite),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::GlamerSpinners,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::Memnite,
                    token: false,
                    power: 1,
                    toughness: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: Card::KrakenHatchling,
                    token: false,
                    power: 2,
                    toughness: 6,
                }),
            ]),
    ];
}
