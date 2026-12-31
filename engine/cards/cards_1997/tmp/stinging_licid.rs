// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Licid {1}{U}
//! Creature — Licid, 1/1
//!
//! {1}{U}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {U} to end this effect.
//! Whenever enchanted creature becomes tapped, this creature deals 2 damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{U}",
                )))),
            ])),
        Ability::triggered(&const { Trigger::becomes_tapped(vellum_card::Subject::AttachedTo) })
            .effect(&deal_damage_to(controller_of(that_card()), 2)),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::StingingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[
                LICID,
                Prop::GreenCreature,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("Attacking taps the creature, and its controller takes 2 damage")
        .actions(&[
            ME.activates(LICID, 0),
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.creature(LICID, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenCreature),
            Resolve,
            ME.life(18),
            ME.pays_to_end(LICID),
            stack(0),
            ME.creature(LICID, true),
            ME.controls(LICID, 1),
        ])];
}
