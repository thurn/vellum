// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Confluence {3}{B}{B}
//! Instant
//!
//! Choose three. You may choose the same mode more than once.
//! • Target player draws a card and loses 1 life.
//! • Target creature gets -2/-2 until end of turn.
//! • Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &sequence(&[draw(target_player(), 1), lose_life(target_player(), 1)]),
                    &[TargetSpec::player()],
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
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    )],
                ),
            ],
        )
        .repeating(),
    )])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
