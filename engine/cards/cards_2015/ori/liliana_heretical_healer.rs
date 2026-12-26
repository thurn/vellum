// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Heretical Healer {1}{B}{B}
//! Legendary Creature — Human Cleric, 2/3
//!
//! Lifelink
//! Whenever another nontoken creature you control dies, exile Liliana, Heretical Healer, then
//! return her to the battlefield transformed under her owner's control. If you do, create a 2/2
//! black Zombie creature token.
//!
//! Liliana, Defiant Necromancer
//! Legendary Planeswalker — Liliana, loyalty 3
//!
//! +2: Each player discards a card.
//! −X: Return target nonlegendary creature card with mana value X from your graveyard to the
//! battlefield.
//! −8: You get an emblem with "Whenever a creature dies, return it to the battlefield under your
//! control at the beginning of the next end step."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static ZOMBIE: CardDef = Token::ZombieToken.card();

const ANOTHER_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

/// Each creature that dies has her ability trigger, and she comes back once. The second ability
/// finds no Liliana to exile, because [CR 400.7] makes her “a new object with no memory of, or
/// relation to, its previous existence”, so nothing returns and no Zombie is created.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
pub static CARD: CardDef = card_with_shape(
    Card::LilianaHereticalHealer,
    PrintedShape::LilianaHereticalHealer,
    &[
        Printed::LilianaHereticalHealer
            .keywords(Keywords::LIFELINK)
            .abilities(&[Ability::triggered(&ANOTHER_DIES).effect(&sequence(&[
                exile(this()),
                return_transformed(those()),
                if_then(Condition::Did, &create_tokens(you(), &ZOMBIE, 1)),
            ]))]),
        Printed::LilianaDefiantNecromancer.abilities(&[
            Ability::loyalty(2).effect(&discard(each_player(), 1)),
            Ability::activated(Cost::loyalty_x())
                .target(&TargetSpec::graveyard_card(Filter::All(&[
                    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    Filter::Types(Types::CREATURE),
                    mana_value_is_x(),
                    yours(),
                ])))
                .effect(&put_onto_battlefield(&onto_battlefield(target()))),
            Ability::loyalty(-8).effect(&get_emblem(you(), &EMBLEM)),
        ]),
    ],
)
.creating(&[&ZOMBIE, &EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Liliana, Defiant Necromancer Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::Types(Types::CREATURE)),
        ))
        .effect(&delay_with(1, Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&onto_battlefield_under(carried_object(), you())),
        ),
    ])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LILIANA: &str = Card::LilianaHereticalHealer;
    /// The back face's name, which the transformed permanent has.
    const NECROMANCER: &str = "Liliana, Defiant Necromancer";
    const ZOMBIE: &str = "Zombie Token";
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;
    const BEARS: &str = Card::GrizzlyBears;
    const ELVES: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two creatures die and she returns once with one Zombie")
            .interaction(&[Card::Pyroclasm, ELVES])
            .battlefield(P0, &[LILIANA, BEARS, ELVES, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[Card::Pyroclasm])
            .actions(&[
                ME.casts(Card::Pyroclasm),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, LILIANA),
                stack(2),
                Resolve,
                ME.has_loyalty(NECROMANCER, 3),
                ME.controls(ZOMBIE, 1),
                Resolve,
                ME.has_loyalty(NECROMANCER, 3),
                ME.controls(ZOMBIE, 1),
            ]),
        Scenario::new("if she dies in response she stays there and makes no Zombie")
            .interaction(&[BOLT])
            .battlefield(P0, &[LILIANA, BEARS, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[BOLT, BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                stack(1),
                ME.casts(BOLT),
                ME.targets(LILIANA),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, LILIANA, 1),
                ME.controls(ZOMBIE, 0),
            ]),
        Scenario::new("a stolen Liliana returns to her owner and the Zombie is yours")
            .interaction(&[Card::ActOfTreason, BOLT])
            .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[LILIANA])
            .hand(P0, &[Card::ActOfTreason, BOLT])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(LILIANA),
                Resolve,
                ME.controls(LILIANA, 1),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                THEM.has_loyalty(NECROMANCER, 3),
                ME.controls(ZOMBIE, 1),
            ]),
        Scenario::new("a token copy of her is exiled for good and makes no Zombie")
            .interaction(&[Card::CacklingCounterpart, Card::MirrorBox, BOLT])
            .battlefield(
                P0,
                &[
                    LILIANA,
                    BEARS,
                    Card::MirrorBox,
                    MOUNTAIN,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::CacklingCounterpart, BOLT])
            .actions(&[
                ME.casts(Card::CacklingCounterpart),
                ME.targets(LILIANA),
                Resolve,
                ME.controls(LILIANA, 2),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, LILIANA),
                Resolve,
                Resolve,
                ME.controls(LILIANA, 0),
                // Only the card came back, so only its ability made a Zombie.
                ME.has_loyalty(NECROMANCER, 3),
                ME.controls(NECROMANCER, 1),
                ME.controls(ZOMBIE, 1),
            ]),
        Scenario::new("−X returns a nonlegendary creature card with exactly that mana value")
            .interaction(&[ELVES])
            .permanents(
                P0,
                &[Permanent::new(LILIANA)
                    .transformed()
                    .counters(CounterKind::Loyalty, 3)],
            )
            .graveyard(P0, &[Card::IsamaruHoundOfKonda, BEARS, ELVES])
            .actions(&[
                ME.activates(NECROMANCER, 1),
                ME.x(1),
                Resolve,
                ME.has_loyalty(NECROMANCER, 2),
                ME.controls(ELVES, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, Card::IsamaruHoundOfKonda, 1),
            ]),
        Scenario::new("the emblem returns an opponent's creature to you at the next end step")
            .interaction(&[BOLT])
            .permanents(
                P0,
                &[
                    Permanent::new(LILIANA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 8),
                    Permanent::new(MOUNTAIN),
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.activates(NECROMANCER, 2),
                Resolve,
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("a creature that dies in an end step returns at the end step after it")
            .interaction(&[BOLT])
            .permanents(
                P0,
                &[
                    Permanent::new(LILIANA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 8),
                    Permanent::new(MOUNTAIN),
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[BOLT])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(NECROMANCER, 2),
                Resolve,
                advance_to(1, TurnStep::End),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                stack(0),
                THEM.has(Zone::Graveyard, BEARS, 1),
                advance_to(2, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("a creature card that left the graveyard does not return")
            .interaction(&[BOLT, Card::RaiseDead])
            .permanents(
                P0,
                &[
                    Permanent::new(LILIANA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 8),
                    Permanent::new(BEARS),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(Card::Swamp),
                ],
            )
            .hand(P0, &[BOLT, Card::RaiseDead])
            .actions(&[
                ME.activates(NECROMANCER, 2),
                Resolve,
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                Resolve,
                ME.casts(Card::RaiseDead),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.controls(BEARS, 0),
            ]),
    ];
}
