// Generated from the card store by `just card header`: notes go below the end marker.
//! Winota, Joiner of Forces {2}{R}{W}
//! Legendary Creature — Human Warrior, 4/4
//!
//! Whenever a non-Human creature you control attacks, look at the top six cards of your library.
//! You may put a Human creature card from among them onto the battlefield tapped and attacking. It
//! gains indestructible until end of turn. Put the rest of the cards on the bottom of your library
//! in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto, Subject};

/// The cards looked at: the top six, and the five left once one has entered.
const SIX: Objects = top_of_library(&Players::You, 6);
const FIVE: Objects = top_of_library(&Players::You, 5);

const NON_HUMAN_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        creature(),
        yours(),
        Filter::Not(&Filter::Subtype(Subtype::Human)),
    ])),
);

const ENTERS_ATTACKING: PutOnto = PutOnto {
    objects: those(),
    under: None,
    tapped: true,
    linked: false,
    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::WinotaJoinerOfForces
    .abilities(&[Ability::triggered(&NON_HUMAN_ATTACKS).effect(&sequence(&[
        look_at(you(), SIX),
        may_choose(
            you(),
            matching(
                &SIX,
                Filter::All(&[creature(), Filter::Subtype(Subtype::Human)]),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        if_else(
            Condition::Did,
            &sequence(&[
                put_onto_battlefield(&ENTERS_ATTACKING),
                // A card that was chosen but could not enter is still one of the six.
                if_else(
                    Condition::Did,
                    &sequence(&[
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                            Duration::EndOfTurn,
                        ),
                        put_into_library(FIVE, LibraryPosition::BottomRandom),
                    ]),
                    &put_into_library(SIX, LibraryPosition::BottomRandom),
                ),
            ]),
            &put_into_library(SIX, LibraryPosition::BottomRandom),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
