// Generated from the card store by `just card header`: notes go below the end marker.
//! Expropriate {7}{U}{U}
//! Sorcery
//!
//! Council's dilemma — Starting with you, each player votes for time or money. For each time vote,
//! take an extra turn after this one. For each money vote, choose a permanent owned by the voter
//! and gain control of it. Exile Expropriate.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TIME: u8 = 0;
const MONEY: u8 = 1;

pub static CARD: CardDef = Printed::Expropriate
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::vote(
            &["time", "money"],
            &sequence(&[
                Effect::for_each_vote(TIME, &extra_turn(you())),
                Effect::for_each_vote(
                    MONEY,
                    &sequence(&[
                        Effect::Choice(ChoiceEffect::ChooseOwnedFrom {
                            from: permanents(Filter::Any),
                            owners: Players::ThatPlayer,
                            filter: Filter::Any,
                        }),
                        modify(those(), &[Modification::Control], Duration::Indefinite),
                    ]),
                ),
            ]),
        ),
        exile(this()),
    ]))])
    .card();
