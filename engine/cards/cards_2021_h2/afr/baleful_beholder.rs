// Generated from the card store by `just card header`: notes go below the end marker.
//! Baleful Beholder {4}{B}{B}
//! Creature — Beholder, 6/5
//!
//! When this creature enters, choose one —
//! • Antimagic Cone — Each opponent sacrifices an enchantment of their choice.
//! • Fear Ray — Creatures you control gain menace until end of turn. (A creature with menace can't
//! be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread e2a79b11fbe3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalefulBeholder
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sacrifice_chosen(each_opponent(), Filter::Types(Types::ENCHANTMENT), 1),
                &[],
            )
            .costed(ManaCost::NONE, Some("Antimagic Cone")),
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::MENACE)],
                    Duration::EndOfTurn,
                ),
                &[],
            )
            .costed(ManaCost::NONE, Some("Fear Ray")),
        ])),
    ])
    .card();
