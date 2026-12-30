// Generated from the card store by `just card header`: notes go below the end marker.
//! Saint Traft and Rem Karolus {U}{R}{W}
//! Legendary Creature — Spirit Human, 3/4
//!
//! Whenever Saint Traft and Rem Karolus becomes tapped, create a 1/1 red Human creature token if
//! this is the first time this ability has resolved this turn. If it's the second time, create a
//! 1/1 blue Spirit creature token with flying. If it's the third time, create a 4/4 white Angel
//! creature token with flying.
//! Whenever you cast a spell that has convoke, untap Saint Traft and Rem Karolus.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static HUMAN: CardDef = Token::HumanToken.card();
static SPIRIT: CardDef = Token::SpiritTokenU.keywords(Keywords::FLYING).card();
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

const fn resolved(times: u8) -> Condition {
    Condition::Compare(
        Amount::TimesResolvedThisTurn,
        Comparison::Equal,
        Amount::Fixed(times),
    )
}

pub static CARD: CardDef = Printed::SaintTraftAndRemKarolus
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            if_then(resolved(1), &create_tokens(you(), &HUMAN, 1)),
            if_then(resolved(2), &create_tokens(you(), &SPIRIT, 1)),
            if_then(resolved(3), &create_tokens(you(), &ANGEL, 1)),
        ])),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Keywords(Keywords::CONVOKE),
        ))
        .effect(&Effect::Untap(this())),
    ])
    .card()
    .creating(&[&HUMAN, &SPIRIT, &ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAFT: &str = Card::SaintTraftAndRemKarolus;
    const RESONATOR: &str = Card::StrionicResonator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "copies of Saint Traft's trigger count as resolutions, and the fourth makes nothing",
        )
        .interaction(&[RESONATOR])
        .battlefield(
            P0,
            &[
                TRAFT,
                RESONATOR,
                RESONATOR,
                RESONATOR,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TRAFT),
            stack(1),
            ME.activates(RESONATOR, 0),
            ME.activates(RESONATOR, 0),
            ME.activates(RESONATOR, 0),
            stack(4),
            Resolve,
            Resolve,
            ME.controls(Token::HumanToken.name, 1),
            Resolve,
            Resolve,
            ME.controls(Token::SpiritTokenU.name, 1),
            Resolve,
            Resolve,
            ME.controls(Token::AngelToken.name, 1),
            Resolve,
            stack(0),
            ME.controls(Token::HumanToken.name, 1),
            ME.controls(Token::SpiritTokenU.name, 1),
            ME.controls(Token::AngelToken.name, 1),
        ]),
        Scenario::new("a spell given convoke by Peri Brown untaps Saint Traft")
            .interaction(&[Card::PeriBrown, Card::MindStone])
            .permanents(
                P0,
                &[
                    Permanent::new(TRAFT).tapped(),
                    Permanent::new(Card::PeriBrown).tapped(),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .hand(P0, &[Card::MindStone])
            .actions(&[
                ME.casts(Card::MindStone),
                stack(2),
                Resolve,
                ME.tapped(TRAFT, 0),
            ]),
    ];
}
