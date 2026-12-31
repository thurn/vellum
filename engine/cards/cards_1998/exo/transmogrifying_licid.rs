// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmogrifying Licid {3}
//! Artifact Creature — Licid, 2/2
//!
//! {1}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {1} to end this effect.
//! Enchanted creature gets +1/+1 and is an artifact in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TransmogrifyingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{1}",
                )))),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddTypes(Types::ARTIFACT),
            ],
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::TransmogrifyingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[LICID, Prop::GreenCreature, Card::Island, Card::Island])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("The enchanted creature gets +1/+1 until the effect is ended")
        .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.creature(LICID, false),
                ME.pt(Prop::GreenCreature, 3, 3),
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.controls(LICID, 1),
                ME.pt(Prop::GreenCreature, 2, 2),
            ])];
}
