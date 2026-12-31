// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurturing Licid {1}{G}
//! Creature — Licid, 1/1
//!
//! {G}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {G} to end this effect.
//! {G}: Regenerate enchanted creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NurturingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{G}",
                )))),
            ])),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::NurturingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[LICID, Card::Forest, Card::Forest, Card::Forest])
        .hand(P1, &[Card::Shock])
        .battlefield(P1, &[Prop::Vanilla, Card::Mountain])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("The enchanted creature regenerates from Shock")
        .interaction(&[Card::Shock])
        .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.creature(LICID, false),
                ME.activates(LICID, 1),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Shock),
                THEM.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.controls(LICID, 1),
            ])];
}
