// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspiring Champion {3}{R}
//! Creature — Astartes Warrior, 3/3
//!
//! Menace
//! Ruinous Ascension — When this creature deals combat damage to a player, sacrifice it. If you do,
//! reveal cards from the top of your library until you reveal a creature card. Put that card onto
//! the battlefield, then shuffle the rest into your library. If that creature is a Demon, it deals
//! damage equal to its power to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{PutTo, Revealed};

/// "That creature", the card the revealing put onto the battlefield.
const THAT_CREATURE: Objects = Objects::LastOfThose;

/// A Demon, and only one that did enter: a card that couldn't is no creature.
const DEMON_THAT_ENTERED: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Demon),
    Filter::InZone(Zone::Battlefield),
]);

pub static CARD: CardDef = Printed::AspiringChampion
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            sacrifice(this()),
            if_then(
                Condition::Did,
                &sequence(&[
                    reveal_until_then(
                        you(),
                        creature(),
                        &Revealed::new(
                            PutTo::Battlefield { tapped: false },
                            LibraryRest::Shuffled,
                        ),
                    ),
                    if_then(
                        Condition::Is(THAT_CREATURE, DEMON_THAT_ENTERED),
                        &Effect::DealDamageFrom {
                            from: THAT_CREATURE,
                            to: &Recipients::Players(Players::EachOpponent),
                            amount: Amount::Power(THAT_CREATURE),
                        },
                    ),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::Then])
        .refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Ruinous Ascension")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMPION: &str = Card::AspiringChampion;
    const DEMON: &str = Card::LordOfThePit;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a Demon revealed by Aspiring Champion damages each opponent")
            .interaction(&[DEMON])
            .seats(3)
            .battlefield(P0, &[CHAMPION])
            .library(P0, &[Card::Island, DEMON, Card::Island])
            .actions(&[
                ME.attacks_with(CHAMPION),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, CHAMPION, 1),
                ME.controls(DEMON, 1),
                ME.has_cards(Zone::Library, 2),
                Player(P1).life(10),
                Player(P2).life(13),
            ]),
        Scenario::new("Aspiring Champion shuffles when it reveals no creature")
            .battlefield(P0, &[CHAMPION])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                ME.attacks_with(CHAMPION),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, CHAMPION, 1),
                ME.has_cards(Zone::Library, 3),
                THEM.life(17),
            ]),
    ];
}
