// Generated from the card store by `just card header`: notes go below the end marker.
//! Sheoldred {3}{B}{B}
//! Legendary Creature — Phyrexian Praetor, 4/5
//!
//! Menace
//! When Sheoldred enters, each opponent sacrifices a nontoken creature or planeswalker of their
//! choice.
//! {4}{B}: Exile Sheoldred, then return it to the battlefield transformed under its owner's
//! control. Activate only as a sorcery and only if an opponent has eight or more cards in their
//! graveyard.
//!
//! The True Scriptures
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — For each opponent, destroy up to one target creature or planeswalker that player controls.
//! II — Each opponent discards three cards, then mills three cards.
//! III — Put all creature cards from all graveyards onto the battlefield under your control. Exile
//! this Saga, then return it to the battlefield (front face up).
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::Sheoldred,
    PrintedShape::Sheoldred,
    &[
        Printed::Sheoldred.keywords(Keywords::MENACE).abilities(&[
            when_enters(&sacrifice_chosen(
                each_opponent(),
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    Filter::Not(&Filter::Token),
                ]),
                1,
            )),
            Ability::activated(Cost::mana(mana("{4}{B}")))
                .as_a_sorcery()
                .only_if(&Condition::Compare(
                    Amount::Most(
                        Players::EachOpponent,
                        &Amount::Count(&graveyard_of(&Players::You)),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(8),
                ))
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::TheTrueScriptures
            .abilities(&[
                Ability::chapter(1)
                    .target(
                        &TargetSpec::permanent(Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::PLANESWALKER),
                        ]))
                        .for_each_opponent(),
                    )
                    .effect(&destroy(target())),
                Ability::chapter(2).effect(&sequence(&[
                    discard(each_opponent(), 3),
                    mill(each_opponent(), 3),
                ])),
                Ability::chapter(3).effect(&sequence(&[
                    put_onto_battlefield(&onto_battlefield_under(
                        Objects::All {
                            zone: Zone::Graveyard,
                            filter: Filter::Types(Types::CREATURE),
                        },
                        you(),
                    )),
                    exile(this()),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ])),
            ])
            .wordings(&[Wording::of(1).joined(&[Join::Then])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = "The True Scriptures";
    const STEAL: &str = Card::StealEnchantment;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "The True Scriptures returns Sheoldred to the player who controlled chapter III",
    )
    .interaction(&[STEAL])
    .at(1, P0, TurnStep::PrecombatMain)
    .hand(P0, &[STEAL])
    .battlefield(P0, &[Card::Island; 2])
    .permanents(
        P1,
        &[Permanent::new(Card::Sheoldred)
            .transformed()
            .counters(CounterKind::Lore, 2)],
    )
    .library(P0, &[Card::Island; 2])
    .library(P1, &[Card::Island; 2])
    .actions(&[
        ME.casts(STEAL),
        Resolve,
        ME.controls(SAGA, 1),
        advance_to(3, TurnStep::PrecombatMain),
        Resolve,
        ME.controls(SAGA, 0),
        ME.controls(Card::Sheoldred, 1),
        THEM.controls(Card::Sheoldred, 0),
    ])];
}
