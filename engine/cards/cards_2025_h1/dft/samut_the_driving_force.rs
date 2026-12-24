// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, the Driving Force {3}{R}{G}{W}
//! Legendary Creature — Human Warrior Cleric, 4/5
//!
//! First strike, vigilance, haste
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Other creatures you control get +X/+0, where X is your speed.
//! Noncreature spells you cast cost {X} less to cast, where X is your speed.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Where X is your speed".
const YOUR_SPEED: Amount = Amount::Speed(Players::You);

pub static CARD: CardDef = Printed::SamutTheDrivingForce
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::start_your_engines(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[Modification::ModifyPtBy {
                power: &YOUR_SPEED,
                toughness: &Amount::Fixed(0),
                signs: PtSigns::Plus,
            }],
        }),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Not(&Filter::Types(Types::CREATURE)),
            SpellCost::LessBy(&YOUR_SPEED),
        )),
    ])
    .card();
