// Generated from the card store by `just card header`: notes go below the end marker.
//! Quickening Licid {1}{W}
//! Creature — Licid, 1/1
//!
//! {1}{W}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {W} to end this effect.
//! Enchanted creature has first strike.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuickeningLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{W}",
                )))),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::QuickeningLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                LICID,
                Prop::GreenCreature,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("A creature with first strike kills its blocker before it deals damage")
        .actions(&[
            ME.activates(LICID, 0),
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.creature(LICID, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenCreature),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ME.controls(Prop::GreenCreature, 1),
            ME.pays_to_end(LICID),
            stack(0),
            ME.creature(LICID, true),
            ME.controls(LICID, 1),
        ])];
}
