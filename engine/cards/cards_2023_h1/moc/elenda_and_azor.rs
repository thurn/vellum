// Generated from the card store by `just card header`: notes go below the end marker.
//! Elenda and Azor {3}{W}{U}{B}
//! Legendary Creature — Vampire Knight Sphinx, 6/6
//!
//! Flying, ward {2}
//! Whenever Elenda and Azor attacks, you may pay {X}{W}{U}{B}. If you do, draw X cards.
//! At the beginning of each end step, you may pay 4 life. If you do, create a number of 1/1 black
//! Vampire Knight creature tokens with lifelink equal to the number of cards you've drawn this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elenda and Azor
static VAMPIRE_KNIGHT: CardDef = Token::VampireKnightToken
    .keywords(Keywords::LIFELINK)
    .card();

pub static CARD: CardDef = Printed::ElendaAndAzor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        whenever_attacks(&sequence(&[
            may_pay(you(), mana("{X}{W}{U}{B}")),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&sequence(
            &[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(4)])),
                if_then(
                    if_you_do(),
                    &create_tokens_arriving(
                        you(),
                        &VAMPIRE_KNIGHT,
                        Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                        Arrival::NONE,
                    ),
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&VAMPIRE_KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ELENDA: &str = Card::ElendaAndAzor;
    const VAMPIRES: &str = "Vampire Knight Token";

    /// Elenda and Azor ready to attack, with five lands and three cards to draw.
    const fn attacks(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(
                P0,
                &[
                    ELENDA,
                    Card::Plains,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        attacks("paying for X draws X cards, and 4 life then makes that many tokens").actions(&[
            ME.attacks_with(ELENDA),
            Resolve,
            ME.yes(),
            ME.x(2),
            ME.has_cards(Zone::Hand, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.yes(),
            ME.life(16),
            ME.controls(VAMPIRES, 2),
        ]),
        attacks("paying with X as zero draws nothing").actions(&[
            ME.attacks_with(ELENDA),
            Resolve,
            ME.yes(),
            ME.x(0),
            ME.has_cards(Zone::Hand, 0),
            ME.tapped(Card::Plains, 1),
        ]),
        Scenario::new("the end step ability still makes tokens once its source has left")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[Card::Unsummon])
            .battlefield(
                P0,
                &[
                    ELENDA,
                    Card::Plains,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(ELENDA),
                Resolve,
                ME.yes(),
                ME.x(1),
                advance_to(1, TurnStep::End),
                stack(1),
                ME.casts(Card::Unsummon),
                Resolve,
                ME.has(Zone::Hand, ELENDA, 1),
                Resolve,
                ME.yes(),
                ME.life(16),
                ME.controls(VAMPIRES, 1),
            ]),
    ];
}
