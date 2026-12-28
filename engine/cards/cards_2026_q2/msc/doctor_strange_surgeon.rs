// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Strange, Surgeon {4}{W}
//! Legendary Creature — Human Doctor Hero, 2/5
//!
//! Lifelink
//! If you would gain life, you gain twice that much life instead.
//! At the beginning of each combat, if you have at least 10 life more than your starting life
//! total, creatures you control get +2/+2 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EACH_COMBAT: Trigger = Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer);
const TEN_ABOVE: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::AtLeast,
    Amount::Plus(10, &Amount::StartingLife(Players::You)),
);

pub static CARD: CardDef = Printed::DoctorStrangeSurgeon
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::replacing(&Replacement::multiplies_life_gained(Players::You, 2)),
        Ability::triggered(&EACH_COMBAT)
            .only_if(&TEN_ABOVE)
            .effect(&modify(
                permanents(creature_you_control()),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
