// Generated from the card store by `just card header`: notes go below the end marker.
//! Turntimber Symbiosis {4}{G}{G}{G}
//! Sorcery
//!
//! Look at the top seven cards of your library. You may put a creature card from among them onto
//! the battlefield. If that card has mana value 3 or less, it enters with three additional +1/+1
//! counters on it. Put the rest on the bottom of your library in a random order.
//!
//! Turntimber, Serpentine Wood
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTRY_COUNTERS: Amount = Amount::If {
    condition: &Condition::Compare(
        Amount::ManaValue(Objects::Those),
        Comparison::AtMost,
        Amount::Fixed(3),
    ),
    then: &Amount::Fixed(3),
    otherwise: &Amount::Fixed(0),
};

pub static CARD: CardDef = card_with_shape(
    Card::TurntimberSymbiosis,
    PrintedShape::TurntimberSymbiosis,
    &[
        Printed::TurntimberSymbiosis.abilities(&[Ability::spell().effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 7)),
            may_choose_hidden(
                you(),
                Objects::Matching(&Objects::LookedAt, creature()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, ENTRY_COUNTERS)],
                ..onto_battlefield_under(those(), you())
            }),
            put_into_library(Objects::LookedAt, LibraryPosition::BottomRandom),
        ]))]),
        Printed::TurntimberSerpentineWood.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ]),
    ],
);
