// Generated from the card store by `just card header`: notes go below the end marker.
//! Braids, Arisen Nightmare {1}{B}{B}
//! Legendary Creature — Nightmare, 3/3
//!
//! At the beginning of your end step, you may sacrifice an artifact, creature, enchantment, land,
//! or planeswalker. If you do, each opponent may sacrifice a permanent of their choice that shares
//! a card type with it. For each opponent who doesn't, that player loses 2 life and you draw a
//! card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An artifact, creature, enchantment, land, or planeswalker": every permanent type but battle.
const ONE_OF_FIVE_TYPES: Filter = Filter::Types(
    Types::ARTIFACT
        .union(Types::CREATURE)
        .union(Types::ENCHANTMENT)
        .union(Types::LAND)
        .union(Types::PLANESWALKER),
);

/// "A permanent of their choice that shares a card type with it."
static SHARING_A_TYPE: [CostPart; 1] = [CostPart::sacrifice(Filter::SharesCardTypeWith(
    &Objects::Sacrificed,
))];

pub static CARD: CardDef = Printed::BraidsArisenNightmare
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(you(), &sacrifice_chosen(you(), ONE_OF_FIVE_TYPES, 1)),
            if_then(
                if_you_do(),
                &each_may_pay(
                    each_opponent(),
                    Cost::of_parts(&SHARING_A_TYPE),
                    &for_each_player(
                        Players::Unpaid,
                        &sequence(&[lose_life(that_player(), 2), draw(you(), 1)]),
                    ),
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRAIDS: &str = Card::BraidsArisenNightmare;
    const FACTORY: &str = Card::MishrasFactory;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: a permanent that shares any card type with the one sacrificed will do. Only the
        // third player, who controls no artifact or creature, loses life.
        Scenario::new("each opponent may give a permanent that shares a card type")
            .seats(3)
            .permanents(
                P0,
                &[
                    Permanent::new(BRAIDS).tapped(),
                    Permanent::new(Prop::ColorlessCreature).tapped(),
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature, Card::Island])
            .battlefield(P2, &[Card::Island])
            .library(P0, &[Card::Swamp; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.picks(Prop::ColorlessCreature),
                THEM.yes(),
                THEM.picks(Prop::Vanilla),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(Card::Island, 1),
                THEM.life(20),
                Player(P2).life(18),
                Player(P2).controls(Card::Island, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // See CR 608.2h: a land that had become an artifact creature was one as it last existed.
        Scenario::new("a sacrificed land that was a creature shares a type with creatures")
            .interaction(&[FACTORY])
            .permanents(
                P0,
                &[
                    Permanent::new(BRAIDS).tapped(),
                    Permanent::new(FACTORY).tapped(),
                ],
            )
            .battlefield(P0, &[Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature, Card::Island])
            .library(P0, &[Card::Swamp; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.activates(FACTORY, 1),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.picks(FACTORY),
                THEM.yes(),
                THEM.picks(Prop::Vanilla),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.life(20),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
