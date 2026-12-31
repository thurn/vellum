// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominating Licid {1}{U}{U}
//! Creature — Licid, 1/1
//!
//! {1}{U}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {U} to end this effect.
//! You control enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominatingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{U}",
                )))),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::DominatingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                LICID,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("Ending the effect gives the creature back")
        .actions(&[
            ME.activates(LICID, 0),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.creature(LICID, false),
            ME.controls(Prop::Vanilla, 1),
            THEM.controls(Prop::Vanilla, 0),
            ME.pays_to_end(LICID),
            stack(0),
            THEM.controls(Prop::Vanilla, 1),
            ME.controls(Prop::Vanilla, 0),
            ME.creature(LICID, true),
        ])];
}
