// Generated from the card store by `just card header`: notes go below the end marker.
//! Atraxa's Skitterfang {3}
//! Artifact Creature — Phyrexian Insect, 2/2
//!
//! This creature enters with three oil counters on it.
//! At the beginning of combat on your turn, you may remove an oil counter from this creature. When
//! you do, target creature you control gains your choice of flying, vigilance, deathtouch, or
//! lifelink until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOICE: [Modification; 4] = [
    Modification::AddKeywords(Keywords::FLYING),
    Modification::AddKeywords(Keywords::VIGILANCE),
    Modification::AddKeywords(Keywords::DEATHTOUCH),
    Modification::AddKeywords(Keywords::LIFELINK),
];

pub static CARD: CardDef = Printed::AtraxasSkitterfang
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(you(), &remove_counters(this(), CounterKind::Oil, 1)),
                reflexive(if_you_do(), 2),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify_by_choice(target(), &CHOICE, Duration::EndOfTurn)),
    ])
    .card();
