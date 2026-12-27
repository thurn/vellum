// Generated from the card store by `just card header`: notes go below the end marker.
//! Reflector Mage {1}{W}{U}
//! Creature — Human Wizard, 2/3
//!
//! When this creature enters, return target creature an opponent controls to its owner's hand. That
//! creature's owner can't cast spells with the same name as that creature until your next turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReflectorMage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            change_rule(
                &RuleChange {
                    players: its_owner(),
                    what: Governed::CastNamed(Named::FirstTarget),
                    when: When::Never,
                },
                Duration::UntilYourNextTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .card();
