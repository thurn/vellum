// Generated from the card store by `just card header`: notes go below the end marker.
//! Calming Licid {2}{W}
//! Creature — Licid, 2/2
//!
//! {W}, {T}: This creature loses this ability and becomes an Aura enchantment with enchant
//! creature. Attach it to target creature. You may pay {W} to end this effect.
//! Enchanted creature can't attack.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalmingLicid
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(this(), LOSES_THIS_AND_BECOMES_AURA, Duration::Indefinite),
                attach(this(), target()),
                Effect::Keyword(&KeywordEffect::MayPayToEnd(&RuleChange::ended_for(mana(
                    "{W}",
                )))),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
    ])
    .grants(&[Ability::spell().target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LICID: &str = Card::CalmingLicid;

    /// P0 has the Licid and the lands to use its ability and to pay once more.
    const SETUP: Scenario = Scenario::setup()
        .battlefield(P0, &[LICID, Card::Plains, Card::Plains])
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Plains, Card::Plains])
        .library(P1, &[Card::Plains, Card::Plains]);

    pub const SCENARIOS: &[Scenario] = &[
        // It stays tapped as an Aura, and P0 pays on P1's turn, with nothing on the stack, so that
        // the creature may attack again.
        SETUP
            .titled("Paying to end the effect lets the creature attack again")
            .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.creature(LICID, false),
                ME.has_subtype(LICID, Subtype::Aura, true),
                ME.has_subtype(LICID, Subtype::Licid, false),
                ME.tapped(LICID, 1),
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.pays_to_end(LICID),
                stack(0),
                ME.creature(LICID, true),
                ME.has_subtype(LICID, Subtype::Licid, true),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
        SETUP
            .titled("The enchanted creature can't attack while the Licid is an Aura")
            .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
                ME.creature(LICID, false),
            ]),
        SETUP
            .titled("Two Licids enchant the same opposing creature")
            .interaction(&[Card::ConvulsingLicid])
            .hand(P0, &[Card::Plains])
            .battlefield(
                P0,
                &[
                    LICID,
                    Card::ConvulsingLicid,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates(Card::ConvulsingLicid, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has_subtype(LICID, Subtype::Aura, true),
                ME.has_subtype(Card::ConvulsingLicid, Subtype::Aura, true),
                stack(0),
            ]),
        // The Licid is no enchantment as the spell resolves, so its target is illegal.
        SETUP
            .titled("Demystify on the Aura does nothing once the effect is ended")
            .interaction(&[Card::Demystify])
            .battlefield(P1, &[Prop::Vanilla, Card::Plains])
            .hand(P1, &[Card::Demystify])
            .actions(&[
                ME.activates(LICID, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Demystify),
                ME.pays_to_end(LICID),
                Resolve,
                ME.controls(LICID, 1),
                ME.creature(LICID, true),
                THEM.has(Zone::Graveyard, Card::Demystify, 1),
            ]),
    ];
}
