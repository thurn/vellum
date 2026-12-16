// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowspear {1}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has trample and lifelink.
//! {1}: Permanents your opponents control lose hexproof and indestructible until end of turn.
//! Equip {2}
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shadowspear
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::LIFELINK)),
            ],
        }),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            permanents(Filter::Whose(&Players::EachOpponent)),
            &[Modification::LoseKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPEAR: &str = Card::Shadowspear;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Equipped creature gets +1/+1, trample, and lifelink in combat")
            .battlefield(P0, &[SPEAR, Prop::Vanilla, Card::Plains, Card::Plains])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(SPEAR, 2),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(23),
                THEM.life(19),
            ]),
        Scenario::new("Unattached Shadowspear removes indestructible so a destroy effect works")
            .interaction(&[Card::DarksteelMyr, Card::Naturalize])
            .battlefield(P0, &[SPEAR, Card::Forest, Card::Forest, Card::Forest])
            .battlefield(P1, &[Card::DarksteelMyr])
            .hand(P0, &[Card::Naturalize])
            .actions(&[
                ME.activates(SPEAR, 1),
                Resolve,
                ME.casts(Card::Naturalize),
                ME.targets(Card::DarksteelMyr),
                Resolve,
                THEM.has(Zone::Graveyard, Card::DarksteelMyr, 1),
            ]),
        Scenario::new(
            "A permanent entering with indestructible after Shadowspear resolves keeps it",
        )
        .interaction(&[Card::DarksteelMyr, Card::Naturalize])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SPEAR, Card::Forest, Card::Forest, Card::Forest])
        .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
        .hand(P0, &[Card::Naturalize])
        .hand(P1, &[Card::DarksteelMyr])
        .actions(&[
            THEM.passes(),
            ME.activates(SPEAR, 1),
            Resolve,
            THEM.casts(Card::DarksteelMyr),
            Resolve,
            THEM.passes(),
            ME.casts(Card::Naturalize),
            ME.targets(Card::DarksteelMyr),
            THEM.controls(Card::DarksteelMyr, 1),
        ]),
        Scenario::new(
            "An indestructible creature with lethal damage dies after Shadowspear resolves",
        )
        .interaction(&[Card::DarksteelMyr, Card::LightningBolt])
        .battlefield(P0, &[SPEAR, Card::Mountain, Card::Mountain])
        .battlefield(P1, &[Card::DarksteelMyr])
        .hand(P0, &[Card::LightningBolt])
        .actions(&[
            ME.casts(Card::LightningBolt),
            ME.targets(Card::DarksteelMyr),
            Resolve,
            THEM.controls(Card::DarksteelMyr, 1),
            ME.activates(SPEAR, 1),
            Resolve,
            THEM.has(Zone::Graveyard, Card::DarksteelMyr, 1),
        ]),
        Scenario::new("Shadowspear lets a spell target a creature that had hexproof")
            .interaction(&[Card::SylvanCaryatid, Card::LightningBolt])
            .battlefield(P0, &[SPEAR, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Card::SylvanCaryatid])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(SPEAR, 1),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::SylvanCaryatid),
                Resolve,
                THEM.has(Zone::Graveyard, Card::SylvanCaryatid, 1),
            ]),
        Scenario::new("Shadowspear leaves the activator's own indestructible permanent alone")
            .interaction(&[Card::DarksteelMyr, Card::LightningBolt])
            .battlefield(
                P0,
                &[SPEAR, Card::DarksteelMyr, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(SPEAR, 1),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Card::DarksteelMyr),
                Resolve,
                ME.controls(Card::DarksteelMyr, 1),
            ]),
        Scenario::new("Shadowspear's effect has ended by the opponent's next turn")
            .interaction(&[Card::DarksteelMyr, Card::Naturalize])
            .battlefield(P0, &[SPEAR, Card::Forest, Card::Forest, Card::Forest])
            .battlefield(P1, &[Card::DarksteelMyr])
            .hand(P0, &[Card::Naturalize])
            .actions(&[
                ME.activates(SPEAR, 1),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                ME.casts(Card::Naturalize),
                ME.targets(Card::DarksteelMyr),
                THEM.controls(Card::DarksteelMyr, 1),
            ]),
    ];
}
