// Generated from the card store by `just card header`: notes go below the end marker.
//! Surrak, the Hunt Caller {2}{G}{G}
//! Legendary Creature — Human Warrior, 5/4
//!
//! Formidable — At the beginning of combat on your turn, if creatures you control have total power
//! 8 or greater, target creature you control gains haste until end of turn. (It can attack and {T}
//! no matter when it came under your control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FORMIDABLE: Condition = Condition::Compare(
    Amount::Power(permanents(creature_you_control())),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::SurrakTheHuntCaller
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&FORMIDABLE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Formidable")])
    .card();
