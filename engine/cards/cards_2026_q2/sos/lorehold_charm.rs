// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Charm {R}{W}
//! Instant
//!
//! Choose one —
//! • Each opponent sacrifices a nontoken artifact of their choice.
//! • Return target artifact or creature card with mana value 2 or less from your graveyard to the
//! battlefield.
//! • Creatures you control get +1/+1 and gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoreholdCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sacrifice_chosen(
                each_opponent(),
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Not(&Filter::Token)]),
                1,
            ),
            &[],
        ),
        Mode::new(
            &return_to_battlefield(target()),
            &[TargetSpec::graveyard_card(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                mana_value_at_most(2),
                yours(),
            ]))],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[creature(), yours()])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
