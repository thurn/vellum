// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrupting Licid {2}{B}
//! Creature — Licid, 2/2
//!
//! {B}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {B} to end this effect.
//! Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black
//! creatures.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorruptingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{B}",
                )))),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::CorruptingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[LICID, Prop::GreenCreature, Card::Swamp, Card::Swamp])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("A creature with fear can't be blocked by a nonblack creature")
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
