// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf the Grey {3}{U}{R}
//! Legendary Creature — Avatar Wizard, 3/4
//!
//! Whenever you cast an instant or sorcery spell, choose one that hasn't been chosen —
//! • You may tap or untap target permanent.
//! • Gandalf deals 3 damage to each opponent.
//! • Copy target instant or sorcery spell you control. You may choose new targets for the copy.
//! • Put Gandalf on top of its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GandalfTheGrey
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).choosing(
            &Modal::choose(
                ModeCount::ONE_UNCHOSEN,
                &[
                    Mode::new(
                        &may(
                            you(),
                            &if_else(
                                Condition::Is(target(), Filter::Tapped),
                                &Effect::Untap(target()),
                                &Effect::Tap(target()),
                            ),
                        ),
                        &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
                    ),
                    Mode::new(
                        &Effect::DealDamage {
                            to: Recipients::Players(each_opponent()),
                            amount: Amount::Fixed(3),
                        },
                        &[],
                    ),
                    Mode::new(
                        &copy_spell(target()),
                        &[TargetSpec::one(
                            TargetKind::Spell,
                            Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::You)]),
                        )],
                    ),
                    Mode::new(&put_into_library(this(), LibraryPosition::Top), &[]),
                ],
            ),
        ),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
