// Generated from the card store by `just card header`: notes go below the end marker.
//! D-7 Battle Cruiser {1}{R}
//! Artifact — Spacecraft, 3/3
//!
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
//! 3+ | At the beginning of combat on your turn, create a 2/1 red Klingon Warrior creature token
//! with haste. Sacrifice it at the beginning of the next end step.
//! 8+ | Flying
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();
pub static CARD: CardDef = Printed::D7BattleCruiser
    .abilities(&[
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[Modification::grant(0)])),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &KLINGON_WARRIOR, 1),
                delay_with(3, those()),
            ]),
        ),
    ])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
