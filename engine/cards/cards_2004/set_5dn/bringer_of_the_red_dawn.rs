// Generated from the card store by `just card header`: notes go below the end marker.
//! Bringer of the Red Dawn {7}{R}{R}
//! Creature — Bringer, 5/5
//!
//! You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
//! Trample
//! At the beginning of your upkeep, you may untap target creature and gain control of it until end
//! of turn. That creature gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringerOfTheRedDawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &sequence(&[
                    Effect::Untap(target()),
                    modify(target(), &[Modification::Control], Duration::EndOfTurn),
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::EndOfTurn,
                    ),
                ]),
            )),
    ])
    .casting(&[CastingOption::alternative(mana("{W}{U}{B}{R}{G}"), &[])])
    .card();
