// Generated from the card store by `just card header`: notes go below the end marker.
//! Convulsing Licid {2}{R}
//! Creature — Licid, 2/2
//!
//! {R}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {R} to end this effect.
//! Enchanted creature can't block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConvulsingLicid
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
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::ConvulsingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[LICID, Prop::GreenCreature, Card::Mountain, Card::Mountain],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Mountain, Card::Mountain])
        .library(P1, &[Card::Mountain, Card::Mountain]);

    pub const SCENARIOS: &[Scenario] = &[SETUP
        .titled("The enchanted creature can't block until the effect is ended")
        .actions(&[
            ME.activates(LICID, 0),
            ME.targets(Prop::Vanilla),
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
