// Generated from the card store by `just card header`: notes go below the end marker.
//! The Measure of a Man {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Exile up to one target nontoken artifact or creature.
//! II — Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
//! III — Return the exiled card to the battlefield under its owner's control. You gain 2 life.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::TheMeasureOfAMan
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Not(&Filter::Token)]),
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                ]),
            ))
            .effect(&exile_linked(target())),
        Ability::chapter(2).effect(&investigate()),
        Ability::chapter(3).effect(&sequence(&[
            return_to_battlefield(exiled_with_this()),
            gain_life(you(), 2),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&crate::tokens::CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The Measure of a Man returns an opponent's creature to that opponent")
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .hand(P0, &[Card::TheMeasureOfAMan])
                .library(P0, &[Card::Island, Card::Island, Card::Island])
                .battlefield(P1, &[Prop::Vanilla])
                .library(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .actions(&[
                    ME.casts(Card::TheMeasureOfAMan),
                    Resolve,
                    ME.target_count(1),
                    Resolve,
                    THEM.controls(Prop::Vanilla, 0),
                    advance_to(5, TurnStep::PrecombatMain),
                    Resolve,
                    THEM.controls(Prop::Vanilla, 1),
                    ME.life(22),
                ]),
        ];
}
