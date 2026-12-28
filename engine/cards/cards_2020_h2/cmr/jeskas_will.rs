// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeska's Will {2}{R}
//! Sorcery
//!
//! Choose one. If you control a commander as you cast this spell, you may choose both instead.
//! • Add {R} for each card in target opponent's hand.
//! • Exile the top three cards of your library. You may play them this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeskasWill
    .abilities(&[Ability::modal(
        &Modal::choose_one(&[
            Mode::new(
                &add_mana_of_kind(
                    you(),
                    ManaColor::Red,
                    Amount::Count(&hand_of(&target_player())),
                ),
                &[TargetSpec::opponent()],
            ),
            Mode::new(
                &sequence(&[
                    exile(top_of_library(&Players::You, 3)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ]),
                &[],
            ),
        ])
        .with_extra(&ExtraModes {
            condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
            max: 2,
            optional: true,
        }),
    )])
    .card();
