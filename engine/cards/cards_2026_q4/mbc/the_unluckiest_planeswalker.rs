// Generated from the card store by `just card header`: notes go below the end marker.
//! The Unluckiest Planeswalker {2}{R}
//! Legendary Planeswalker, loyalty 4
//!
//! Rulebreaker — A deck with this commander can have Aura cards of any color identity and any basic
//! land cards.
//! +1: Add one mana of any color. When you spend this mana to cast an Aura spell this turn, create
//! a 1/1 red Gremlin creature token.
//! −3: Discard your hand, then draw cards equal to twice the number of Auras you control. For each
//! Aura attached to you, attach it to an opponent of your choice.
//! The Unluckiest Planeswalker can be your commander.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Unluckiest Planeswalker
static GREMLIN: CardDef = Token::GremlinToken.card();

const AURA: Filter = Filter::Subtype(Subtype::Aura);

static GREMLIN_FOR_AN_AURA: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::TriggersThisTurn {
        spells: AURA,
        ability: AbilityIx::new(2),
    }),
};

pub static CARD: CardDef = Printed::TheUnluckiestPlaneswalker
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::SubtypeAndBasicLands(Subtype::Aura),
        )),
        Ability::activated(Cost::loyalty(1)).effect(&add_restricted_mana_of_one_color(
            you(),
            Amount::Fixed(1),
            &GREMLIN_FOR_AN_AURA,
        )),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&create_tokens(you(), &GREMLIN, 1)),
        Ability::activated(Cost::loyalty(-3)).effect(&sequence(&[
            Effect::Discard {
                player: you(),
                count: Amount::Count(&hand_of(&Players::You)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        AURA,
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            },
            reattach_each_to_chosen_opponent(permanents(Filter::All(&[
                AURA,
                Filter::AttachedToPlayer(&Players::You),
            ]))),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(3)
        .joined(&[Join::Then, Join::Stop])
        .says_number_of()])
    .card()
    .creating(&[&GREMLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WALKER: &str = Card::TheUnluckiestPlaneswalker;
    const CURSE: &str = Card::CurseOfThePiercedHeart;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An Aura spell the mana pays for makes a Gremlin")
            .interaction(&[CURSE])
            .battlefield(P0, &[WALKER, Card::Mountain])
            .hand(P0, &[CURSE])
            .actions(&[
                ME.activates(WALKER, 1),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(Token::GremlinToken.name, 1),
                Resolve,
                ME.controls(CURSE, 1),
            ]),
        Scenario::new("A creature spell the mana pays for makes no Gremlin")
            .battlefield(P0, &[WALKER, Card::Mountain])
            .hand(P0, &[BEARS])
            .actions(&[
                ME.activates(WALKER, 1),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.controls(Token::GremlinToken.name, 0),
            ]),
        Scenario::new("Mana kept until your next turn makes no Gremlin")
            .interaction(&[CURSE, Card::Upwelling])
            .battlefield(P0, &[WALKER, Card::Upwelling, Card::Mountain])
            .hand(P0, &[CURSE])
            .library(P0, &[Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(WALKER, 1),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(CURSE, 1),
                ME.controls(Token::GremlinToken.name, 0),
            ]),
        Scenario::new(
            "The hand becomes two cards for each Aura and the sole opponent gets the Curse",
        )
        .interaction(&[CURSE])
        .battlefield(P0, &[WALKER, Card::Mountain, Card::Mountain])
        .hand(P0, &[CURSE, BEARS, BEARS, BEARS])
        .library(P0, &[Card::Island; 5])
        .library(P1, &[Card::Island; 2])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(ME),
            Resolve,
            ME.activates(WALKER, 3),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 3),
            ME.has_cards(Zone::Hand, 2),
            ME.controls(CURSE, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.life(19),
            ME.life(20),
        ]),
        Scenario::new("An opponent's Curse on you goes to them and draws you nothing")
            .interaction(&[Card::CurseOfTheBloodyTome])
            .battlefield(P0, &[WALKER])
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Card::CurseOfTheBloodyTome])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 6])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::CurseOfTheBloodyTome),
                THEM.targets_player(ME),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Graveyard, 2),
                ME.activates(WALKER, 3),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Graveyard, 2),
            ]),
        Scenario::new("Each Curse on you goes to an opponent of its own in a game of three")
            .interaction(&[CURSE])
            .seats(3)
            .battlefield(
                P0,
                &[
                    WALKER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[CURSE, CURSE])
            .library(P0, &[Card::Island; 6])
            .library(P1, &[Card::Island; 3])
            .library(P2, &[Card::Island; 3])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                ME.activates(WALKER, 3),
                Resolve,
                ME.chooses_player(Player(P2)),
                ME.chooses_player(Player(P1)),
                ME.has_cards(Zone::Hand, 4),
                advance_to(3, TurnStep::PrecombatMain),
                Player(P1).life(19),
                Player(P2).life(19),
                ME.life(20),
            ]),
    ];
}
