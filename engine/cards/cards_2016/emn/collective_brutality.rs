// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Brutality {1}{B}
//! Sorcery
//!
//! Escalate—Discard a card. (Pay this cost for each mode chosen beyond the first.)
//! Choose one or more —
//! • Target opponent reveals their hand. You choose an instant or sorcery card from it. That player
//! discards that card.
//! • Target creature gets -2/-2 until end of turn.
//! • Target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveBrutality
    .abilities(&[Ability::modal_escalating(
        &Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &sequence(&[
                        reveal(hand_of(&target_player())),
                        choose(
                            you(),
                            cards_in(Zone::Hand, &target_player(), instant_or_sorcery()),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                        discard_cards(those()),
                    ]),
                    &[TargetSpec::opponent()],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-2, -2)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &sequence(&[lose_life(target_player(), 2), gain_life(you(), 2)]),
                    &[TargetSpec::opponent()],
                ),
            ],
        ),
        &CostPart::discard(Filter::Any),
    )])
    .card();
