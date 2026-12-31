// Generated from the card store by `just card header`: notes go below the end marker.
//! Enraging Licid {1}{R}
//! Creature — Licid, 1/1
//!
//! {R}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {R} to end this effect.
//! Enchanted creature has haste.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnragingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{R}",
                )))),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::EnragingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                LICID,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Card::Forest,
            ],
        )
        .battlefield(P1, &[])
        .hand(P0, &[Card::GrizzlyBears])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("A creature cast this turn can attack with haste")
            .actions(&[
                ME.casts(Card::GrizzlyBears),
                Resolve,
                ME.activates(LICID, 0),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.creature(LICID, false),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::GrizzlyBears),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.controls(LICID, 1),
            ]),
        Scenario::new("enchantedcreaturediestest")
            .titled("a Licid on a creature that is destroyed goes to the graveyard")
            .interaction(&["Doom Blade"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Pillarfield Ox", "Enraging Licid", "Mountain"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Swamp", "Swamp"])
            .hand(P1, &["Doom Blade"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::activate(P0, "Enraging Licid", 0),
                Action::choose(P0, DecisionKind::Target, "Pillarfield Ox"),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, "Doom Blade"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Enraging Licid",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Pillarfield Ox"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Enraging Licid"),
                    count: 1,
                }),
            ]),
    ];
}
