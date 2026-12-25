// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Elementalist {B}{B}
//! Creature — Human Wizard, 1/1
//!
//! {2}{R}: Target creature gets +1/+0 until end of turn.
//! {U}{U}: Target creature you control gains flying until end of turn. Sacrifice it at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread 4af378cd3ba5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanElementalist
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{U}{U}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
                delay_with(2, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
