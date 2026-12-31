// Generated from the card store by `just card header`: notes go below the end marker.
//! Gliding Licid {2}{U}
//! Creature — Licid, 2/2
//!
//! {U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {U} to end this effect.
//! Enchanted creature has flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlidingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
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
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::GlidingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[LICID, Prop::GreenCreature, Card::Island, Card::Island])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("A creature with flying can't be blocked by a creature without it")
        .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.creature(LICID, false),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.controls(LICID, 1),
            ])];
}
