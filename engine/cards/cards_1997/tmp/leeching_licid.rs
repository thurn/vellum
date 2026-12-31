// Generated from the card store by `just card header`: notes go below the end marker.
//! Leeching Licid {1}{B}
//! Creature — Licid, 1/1
//!
//! {B}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {B} to end this effect.
//! At the beginning of the upkeep of enchanted creature's controller, this creature deals 1 damage
//! to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeechingLicid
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
        Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&deal_damage_to(that_player(), 1)),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::LeechingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[LICID, Card::Swamp, Card::Swamp])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("The enchanted creature's controller is damaged in their upkeep")
        .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.creature(LICID, false),
                ME.life(20),
                THEM.life(20),
                advance_to(2, TurnStep::Draw),
                THEM.life(19),
                ME.life(20),
                THEM.passes(),
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.controls(LICID, 1),
            ])];
}
