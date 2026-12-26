// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamshackle Geist {1}{U}{U}
//! Creature — Spirit, 3/1
//!
//! Flying
//! At the beginning of combat on your turn, choose up to one —
//! • Tap target creature.
//! • Target creature doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 921e0953d55b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamshackleGeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).choosing(
            &Modal::choose(
                ModeCount::up_to(&Amount::Fixed(1), 2),
                &[
                    Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
                    Mode::new(&skip_next_untap(target()), &[TargetSpec::creature()]),
                ],
            ),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
