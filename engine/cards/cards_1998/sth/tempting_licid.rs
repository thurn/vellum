// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempting Licid {2}{G}
//! Creature — Licid, 2/2
//!
//! {G}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {G} to end this effect.
//! All creatures able to block enchanted creature do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptingLicid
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
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::TemptingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[LICID, Prop::GreenCreature, Card::Forest, Card::Forest],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Forest, Card::Forest])
        .library(P1, &[Card::Forest, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("The enchanted creature must be blocked, and the Licid is a creature again")
            .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.creature(LICID, false),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Graveyard, LICID, 1),
            ]),
        SETUP
            .titled("Nothing has to block once the effect is ended")
            .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.controls(LICID, 1),
            ]),
    ];
}
