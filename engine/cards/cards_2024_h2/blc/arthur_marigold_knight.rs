// Generated from the card store by `just card header`: notes go below the end marker.
//! Arthur, Marigold Knight {2}{U}{R}{W}
//! Legendary Creature — Mouse Knight, 4/5
//!
//! Haste
//! Whenever Arthur and at least one other creature attack, look at the top six cards of your
//! library. You may put a creature card from among them onto the battlefield tapped and attacking.
//! Put the rest on the bottom of your library in a random order. Return that creature to its
//! owner's hand at end of combat.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static CREATURE: Filter = creature();

pub static CARD: CardDef = Printed::ArthurMarigoldKnight
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::attacks_with_other(
            Subject::This,
            &CREATURE,
            Players::You,
        ))
        .effect(&sequence(&[
            dig_choose(
                you(),
                6,
                &Choose {
                    count: 1,
                    up_to: true,
                    filter: creature(),
                    to: PutTo::BattlefieldAttacking,
                    different: None,
                },
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&return_to_hand(Objects::Carried)),
    ])
    .card();
