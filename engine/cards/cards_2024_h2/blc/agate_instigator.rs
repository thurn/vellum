// Generated from the card store by `just card header`: notes go below the end marker.
//! Agate Instigator {1}{R}
//! Creature — Lizard Rogue, 1/3
//!
//! Offspring {1}{R} (You may pay an additional {1}{R} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Whenever another creature you control enters, this creature deals 1 damage to each opponent.
// End of the generated card header.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AgateInstigator
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&TRIGGER_0).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .casting(&[CastingOption::Offspring(mana("{1}{R}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INSTIGATOR: &str = Card::AgateInstigator;
    const WITH_OFFSPRING: Action = Action::Cast {
        player: P0,
        card: INSTIGATOR,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[INSTIGATOR])
            .battlefield(P0, &[Card::Mountain; 4])
    }

    // Wings makes the Instigator a Shapeshifter so Shapesharer can change what offspring copies.
    const fn copy(
        name: &'static str,
        creatures: &'static [Permanent],
        cards: &'static [&'static str],
    ) -> Scenario {
        setup(name)
            .interaction(cards)
            .hand(P1, &[Card::WingsOfVelisVel])
            .battlefield(P1, &[Card::Island; 8])
            .permanents(P1, creatures)
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Beast Whisperer sees one spell even with mana for two offspring payments")
            .interaction(&[Card::BeastWhisperer])
            .hand(P0, &[INSTIGATOR])
            .battlefield(P0, &[Card::Mountain; 6])
            .permanents(P0, &[Permanent::new(Card::BeastWhisperer)])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.deciding(DecisionKind::Priority, 3),
                WITH_OFFSPRING,
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
                Resolve,
                Resolve,
                ME.tapped(Card::Mountain, 4),
                ME.controls(INSTIGATOR, 2),
                ME.token_pt(INSTIGATOR, 1, 1),
                stack(1),
                Resolve,
                THEM.life(19),
                ME.has_cards(Zone::Hand, 1),
                stack(0),
            ]),
        setup("Dress Down prevents the paid offspring ability from triggering")
            .interaction(&[Card::DressDown])
            .battlefield(P1, &[Card::DressDown])
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.tapped(Card::Mountain, 4),
                ME.controls(INSTIGATOR, 1),
                stack(0),
                THEM.life(20),
            ]),
        setup("Countering Agate Instigator leaves no offspring")
            .hand(P1, &[Prop::Instant])
            .battlefield(P1, &[Card::Island; 2])
            .actions(&[
                WITH_OFFSPRING,
                THEM.casts(Prop::Instant),
                stack(0),
                ME.has(Zone::Graveyard, INSTIGATOR, 1),
                ME.controls(INSTIGATOR, 0),
            ]),
        Scenario::new("After Unsummon the offspring alone deals damage for the next creature")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[INSTIGATOR, Card::Unsummon, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                ME.has(Zone::Hand, INSTIGATOR, 1),
                Resolve,
                ME.token_pt(INSTIGATOR, 1, 1),
                stack(0),
                THEM.life(20),
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                Resolve,
                THEM.life(19),
            ]),
        Scenario::new("The offspring does not inherit the Instigator's +1/+1 counter")
            .interaction(&[Card::Battlegrowth])
            .hand(P0, &[INSTIGATOR, Card::Battlegrowth])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                WITH_OFFSPRING,
                Resolve,
                ME.casts(Card::Battlegrowth),
                Resolve,
                Resolve,
                ME.pt(INSTIGATOR, 2, 4),
                ME.token_pt(INSTIGATOR, 1, 1),
                Resolve,
                THEM.life(19),
            ]),
        copy(
            "Offspring copies Wall of Omens as a 1/1 and the token draws a card",
            &[
                Permanent::new(Card::Shapesharer),
                Permanent::new(Card::WallOfOmens),
            ],
            &[Card::WingsOfVelisVel, Card::Shapesharer, Card::WallOfOmens],
        )
        .library(P0, &[Card::Island, Card::Forest])
        .actions(&[
            WITH_OFFSPRING,
            Resolve,
            ME.passes(),
            THEM.casts(Card::WingsOfVelisVel),
            THEM.targets(INSTIGATOR),
            Resolve,
            ME.passes(),
            THEM.activates(Card::Shapesharer, 0),
            THEM.targets(INSTIGATOR),
            THEM.targets(Card::WallOfOmens),
            Resolve,
            Resolve,
            ME.pt(Card::WallOfOmens, 4, 4),
            ME.token_pt(Card::WallOfOmens, 1, 1),
            Resolve,
            ME.has(Zone::Hand, Card::Island, 1),
            stack(0),
        ]),
        copy(
            "Offspring copying Adaptive Shimmerer enters with three counters on a 1/1",
            &[
                Permanent::new(Card::Shapesharer),
                Permanent::new(Card::AdaptiveShimmerer).counters(CounterKind::PlusOne, 3),
            ],
            &[
                Card::WingsOfVelisVel,
                Card::Shapesharer,
                Card::AdaptiveShimmerer,
            ],
        )
        .actions(&[
            WITH_OFFSPRING,
            Resolve,
            ME.passes(),
            THEM.casts(Card::WingsOfVelisVel),
            THEM.targets(INSTIGATOR),
            Resolve,
            ME.passes(),
            THEM.activates(Card::Shapesharer, 0),
            THEM.targets(INSTIGATOR),
            THEM.targets(Card::AdaptiveShimmerer),
            Resolve,
            Resolve,
            ME.token_pt(Card::AdaptiveShimmerer, 4, 4),
            stack(0),
        ]),
    ];
}
