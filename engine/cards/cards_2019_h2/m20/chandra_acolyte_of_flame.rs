// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Acolyte of Flame {1}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! 0: Put a loyalty counter on each red planeswalker you control.
//! 0: Create two 1/1 red Elemental creature tokens. They gain haste. Sacrifice them at the
//! beginning of the next end step.
//! −2: You may cast target instant or sorcery card with mana value 3 or less from your graveyard.
//! If that spell would be put into your graveyard, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = Printed::ChandraAcolyteOfFlame
    .abilities(&[
        Ability::activated(Cost::loyalty(0)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                yours(),
                Filter::Colors(Colors::RED),
            ])),
            CounterKind::Loyalty,
            1,
        )),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 2),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(3, those()),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
                    Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&may_cast_on(
                you(),
                target(),
                &const { CastTerms::PLAIN.exiled_instead() },
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
