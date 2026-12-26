// Generated from the card store by `just card header`: notes go below the end marker.
//! Dovin, Architect of Law {4}{W}{U}
//! Legendary Planeswalker — Dovin, loyalty 5
//!
//! +1: You gain 2 life and draw a card.
//! −1: Tap target creature. It doesn't untap during its controller's next untap step.
//! −9: Tap all permanents target opponent controls. That player skips their next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DovinArchitectOfLaw
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .effect(&sequence(&[gain_life(you(), 2), draw(you(), 1)])),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
            ])),
        Ability::activated(Cost::loyalty(-9))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                Effect::Tap(permanents_controlled_by(&target_player(), Filter::Any)),
                Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipUntapStep(
                    target_player(),
                ))),
            ])),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::And]),
        Wording::of(1)
            .joined(&[Join::Stop])
            .refers(&[(0, Reference::It)]),
    ])
    .card();
