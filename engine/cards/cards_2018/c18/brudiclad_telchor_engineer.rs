// Generated from the card store by `just card header`: notes go below the end marker.
//! Brudiclad, Telchor Engineer {4}{U}{R}
//! Legendary Artifact Creature — Phyrexian Artificer, 4/4
//!
//! Creature tokens you control have haste.
//! At the beginning of combat on your turn, create a 2/1 blue Phyrexian Myr artifact creature
//! token. Then you may choose a token you control. If you do, each other token you control becomes
//! a copy of that token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MYR: CardDef = Token::PhyrexianMyrToken.card();

const TOKENS_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Token,
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::BrudicladTelchorEngineer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &MYR, 1),
                may_choose(
                    you(),
                    TOKENS_YOU_CONTROL,
                    Prompt::new(Purpose::Choose).most(1),
                ),
                if_then(
                    if_you_do(),
                    &become_copy(
                        Objects::ExceptThose(&TOKENS_YOU_CONTROL),
                        those(),
                        Duration::Indefinite,
                    ),
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&MYR]);
