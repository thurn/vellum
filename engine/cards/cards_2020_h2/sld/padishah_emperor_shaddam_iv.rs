// Generated from the card store by `just card header`: notes go below the end marker.
//! Padishah Emperor Shaddam IV {5}{B}{B}
//! Legendary Creature — Human Noble, 2/4
//!
//! When Padishah Emperor Shaddam IV enters, you become the monarch.
//! Whenever another nontoken creature dies while you're the monarch, you may pay 1 life. If you do,
//! create a Treasure token.
//! At the beginning of your end step, destroy target creature with the greatest power among
//! creatures your opponents control.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::Subject;

const ANOTHER_NONTOKEN_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
);

const THEIR_GREATEST: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::GreatestAmong(Stat::Power, Types::CREATURE, &Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::PadishahEmperorShaddamIv
    .abilities(&[
        when_enters(&become_monarch(you())),
        Ability::triggered(&ANOTHER_NONTOKEN_CREATURE_DIES)
            .triggers_while(&Condition::Holds(Players::You, PlayerDesignation::Monarch))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
                if_then(if_you_do(), &create_tokens(you(), &TREASURE, 1)),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::permanent(THEIR_GREATEST))
            .effect(&destroy(target())),
    ])
    .card()
    .creating(&[&TREASURE, &crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHADDAM: &str = Card::PadishahEmperorShaddamIv;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shaddam destroys the greatest of all your opponents' creatures")
            .seats(4)
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[SHADDAM, Card::CrawWurm])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::GreenWhiteCreature])
            .battlefield(P3, &[Prop::GreenCreature])
            .actions(&[
                advance_to(1, TurnStep::End),
                // The Watchwolf is the only legal target: your own Craw Wurm is not compared.
                Resolve,
                Player(P2).has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                Player(P1).controls(Prop::Vanilla, 1),
                Player(P3).controls(Prop::GreenCreature, 1),
            ]),
        Scenario::new("Either of two opponents' creatures tied for the greatest may be destroyed")
            .seats(3)
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[SHADDAM])
            .battlefield(P1, &[Prop::Vanilla, Prop::ColorlessCreature])
            .battlefield(P2, &[Prop::GreenCreature])
            .actions(&[
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                Player(P2).has(Zone::Graveyard, Prop::GreenCreature, 1),
                Player(P1).controls(Prop::Vanilla, 1),
            ]),
        // One that can't be targeted is still the greatest, so no weaker creature is.
        Scenario::new("A hexproof creature with the greatest power leaves nothing to destroy")
            .interaction(&[Card::SiegeBehemoth])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[SHADDAM])
            .battlefield(P1, &[Card::SiegeBehemoth, Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(Card::SiegeBehemoth, 1),
                THEM.controls(Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("The target is illegal once another creature has greater power")
            .interaction(&[Card::GiantGrowth])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[SHADDAM])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenWhiteCreature, Card::Forest])
            .hand(P1, &[Card::GiantGrowth])
            .actions(&[
                advance_to(1, TurnStep::End),
                ME.passes(),
                THEM.casts(Card::GiantGrowth),
                THEM.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::GreenWhiteCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("The monarch pays 1 life for a Treasure as another nontoken creature dies")
            .interaction(&[Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                    SWAMP,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[SHADDAM, Card::LightningBolt])
            .actions(&[
                ME.casts(SHADDAM),
                Resolve,
                Resolve,
                ME.designation(vellum_card::PlayerDesignation::Monarch, true),
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::GreenCreature),
                Resolve,
                stack(1),
                Resolve,
                ME.yes(),
                ME.life(19),
                ME.controls("Treasure Token", 1),
            ]),
        Scenario::new("Shaddam does not trigger on a death while you aren't the monarch")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[SHADDAM, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::GreenCreature),
                Resolve,
                stack(0),
            ]),
    ];
}
