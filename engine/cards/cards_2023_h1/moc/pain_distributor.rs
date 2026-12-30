// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain Distributor {2}{R}
//! Creature — Devil Citizen, 2/3
//!
//! Menace
//! Whenever a player casts their first spell each turn, they create a Treasure token.
//! Whenever an artifact an opponent controls is put into a graveyard from the battlefield, this
//! creature deals 1 damage to that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static TREASURE: CardDef = Token::TreasureToken.card();

const AN_OPPONENTS_ARTIFACT: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::PainDistributor
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(each_player(), Filter::Any).numbered(CastNumber::ByCaster(1)),
        )
        .effect(&create_tokens(Players::ThatPlayer, &TREASURE, 1)),
        Ability::triggered(&AN_OPPONENTS_ARTIFACT)
            .effect(&deal_damage_to(Players::ControllerOf(that_card()), 1)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEVIL: &str = Card::PainDistributor;
    const BOLT: &str = Card::LightningBolt;
    const COUNTER: &str = Card::Counterspell;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "each player's first spell, even a countered one, gets its caster a Treasure",
        )
        .seats(3)
        .interaction(&[BOLT])
        .battlefield(P0, &[DEVIL, Card::Island, Card::Island])
        .battlefield(P1, &[Card::Mountain, Card::Mountain])
        .battlefield(P2, &[Card::Mountain])
        .hand(P0, &[COUNTER])
        .hand(P1, &[BOLT, BOLT])
        .hand(P2, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.controls(Token::TreasureToken.name, 1),
            ME.casts(COUNTER),
            Resolve,
            ME.controls(Token::TreasureToken.name, 1),
            Resolve,
            ME.life(20),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.controls(Token::TreasureToken.name, 1),
        ]),
        Scenario::new("a stolen artifact's death damages the opponent who controlled it")
            .seats(3)
            .interaction(&[BOLT, Card::ControlMagic])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DEVIL, Prop::ColorlessCreature, Card::Mountain])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[BOLT])
            .hand(P1, &[Card::ControlMagic])
            .actions(&[
                THEM.casts(Card::ControlMagic),
                THEM.targets(Prop::ColorlessCreature),
                Resolve,
                Resolve,
                THEM.controls(Prop::ColorlessCreature, 1),
                THEM.passes(),
                ME.casts(BOLT),
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
    ];
}
