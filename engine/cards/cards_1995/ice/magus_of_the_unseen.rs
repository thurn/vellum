// Generated from the card store by `just card header`: notes go below the end marker.
//! Magus of the Unseen {1}{U}
//! Creature — Human Wizard, 1/1
//!
//! {1}{U}, {T}: Untap target artifact an opponent controls and gain control of it until end of
//! turn. It gains haste until end of turn. When you lose control of the artifact, tap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MagusOfTheUnseen
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::control_changes(
                Subject::Carried(Filter::Any),
                Players::EachPlayer,
                Players::You,
            )
            .next(),
        )
        .effect(&Effect::Tap(carried_object())),
    ])
    .card();
