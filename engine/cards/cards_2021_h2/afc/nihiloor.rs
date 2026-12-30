// Generated from the card store by `just card header`: notes go below the end marker.
//! Nihiloor {2}{W}{U}{B}
//! Legendary Creature — Horror, 3/5
//!
//! When Nihiloor enters, for each opponent, tap up to one untapped creature you control. When you
//! do, gain control of target creature that player controls with power less than or equal to the
//! tapped creature's power for as long as you control Nihiloor.
//! Whenever you attack with a creature an opponent owns, you gain 2 life and that player loses 2
//! life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A creature no stronger than the one tapped, both read as the target is chosen and again as the
/// ability resolves.
const NO_STRONGER_THAN_THE_TAPPED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::Power,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Power(Objects::Carried)),
    ),
]);

/// A creature you control that an opponent owns.
const BORROWED: Filter = Filter::All(&[creature(), yours(), Filter::Owned(&Players::EachOpponent)]);

pub static CARD: CardDef = Printed::Nihiloor
    .abilities(&[
        when_enters(&tap_one_for_each(
            each_opponent(),
            creature_you_control(),
            1,
        )),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(NO_STRONGER_THAN_THE_TAPPED).that_player_controls())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::A(BORROWED),
        ))
        .effect(&sequence(&[
            gain_life(you(), 2),
            lose_life(Players::OwnerOf(Objects::TriggeredOn), 2),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
