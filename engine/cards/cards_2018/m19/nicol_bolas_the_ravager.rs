// Generated from the card store by `just card header`: notes go below the end marker.
//! Nicol Bolas, the Ravager {1}{U}{B}{R}
//! Legendary Creature — Elder Dragon, 4/4
//!
//! Flying
//! When Nicol Bolas enters, each opponent discards a card.
//! {4}{U}{B}{R}: Exile Nicol Bolas, then return him to the battlefield transformed under his
//! owner's control. Activate only as a sorcery.
//!
//! Nicol Bolas, the Arisen
//! Legendary Planeswalker — Bolas, loyalty 7
//!
//! +2: Draw two cards.
//! −3: Nicol Bolas deals 10 damage to target creature or planeswalker.
//! −4: Put target creature or planeswalker card from a graveyard onto the battlefield under your
//! control.
//! −12: Exile all but the bottom card of target player's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::NicolBolasTheRavager,
    PrintedShape::NicolBolasTheRavager,
    &[
        Printed::NicolBolasTheRavager
            .keywords(Keywords::FLYING)
            .abilities(&[
                when_enters(&discard(each_opponent(), 1)),
                Ability::activated(Cost::mana(mana("{4}{U}{B}{R}")))
                    .as_a_sorcery()
                    .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ]),
        Printed::NicolBolasTheArisen.abilities(&[
            Ability::loyalty(2).effect(&draw(you(), 2)),
            Ability::loyalty(-3)
                .target(&TargetSpec::permanent(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ])))
                .effect(&Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(10),
                }),
            Ability::loyalty(-4)
                .target(&TargetSpec::graveyard_card(Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ])))
                .effect(&put_onto_battlefield(&onto_battlefield_under(
                    target(),
                    you(),
                ))),
            Ability::loyalty(-12)
                .target(&TargetSpec::player())
                .effect(&exile(Objects::LibraryTop {
                    players: &target_player(),
                    count: &Amount::Difference(
                        &Amount::Count(&library_of(&target_player())),
                        &Amount::Fixed(1),
                    ),
                })),
        ]),
    ],
);
