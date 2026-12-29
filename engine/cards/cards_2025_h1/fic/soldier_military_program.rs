// Generated from the card store by `just card header`: notes go below the end marker.
//! SOLDIER Military Program {2}{W}
//! Enchantment
//!
//! At the beginning of combat on your turn, choose one. If you control a commander, you may choose
//! both instead.
//! • Create a 1/1 white Soldier creature token.
//! • Put a +1/+1 counter on each of up to two Soldiers you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SoldierMilitaryProgram
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).choosing(
            &Modal::choose_one(&[
                Mode::new(&create_tokens(you(), &SOLDIER, 1), &[]),
                Mode::new(
                    &sequence(&[
                        Effect::ChooseCards {
                            player: you(),
                            among: permanents(Filter::All(&[
                                Filter::Subtype(Subtype::Soldier),
                                yours(),
                            ])),
                            count: Amount::Fixed(2),
                            limit: PickLimit::UpTo,
                            prompt: Prompt::new(Purpose::Choose),
                        },
                        add_counters(those(), CounterKind::PlusOne, 1),
                    ]),
                    &[],
                ),
            ])
            .with_extra(&ExtraModes {
                condition: exists(&permanents(Filter::All(&[yours(), Filter::Commander]))),
                max: 2,
                optional: true,
            }),
        ),
    ])
    .card()
    .creating(&[&SOLDIER]);
