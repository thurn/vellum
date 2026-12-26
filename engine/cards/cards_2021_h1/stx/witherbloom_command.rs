// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherbloom Command {B}{G}
//! Sorcery
//!
//! Choose two —
//! • Target player mills three cards, then you return a land card from your graveyard to your hand.
//! • Destroy target noncreature, nonland permanent with mana value 2 or less.
//! • Target creature gets -3/-1 until end of turn.
//! • Target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherbloomCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &sequence(&[
                    mill(target_player(), 3),
                    sequence(&[
                        choose(
                            you(),
                            cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
                            Prompt::new(Purpose::Choose)
                                .most(1)
                                .places(Place::Hand, Place::None),
                        ),
                        return_to_hand(those()),
                    ]),
                ]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                        Filter::Not(&Filter::Types(Types::LAND)),
                        mana_value_at_most(2),
                    ]),
                )],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-3, -1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &sequence(&[lose_life(target_player(), 2), gain_life(you(), 2)]),
                &[TargetSpec::opponent()],
            ),
        ],
    ))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
