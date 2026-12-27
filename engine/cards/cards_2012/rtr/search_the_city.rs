// Generated from the card store by `just card header`: notes go below the end marker.
//! Search the City {4}{U}
//! Enchantment
//!
//! When this enchantment enters, exile the top five cards of your library.
//! Whenever you play a card with the same name as one of the exiled cards, you may put one of those
//! cards with that name into its owner's hand. Then if there are no cards exiled with this
//! enchantment, sacrifice it. If you do, take an extra turn after this one.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYS_SAME_NAME: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PlaysFrom {
        from: vellum_card::ZoneSet::ALL,
        lands: true,
    },
    vellum_card::Subject::A(Filter::SameNameAs(&Objects::ExiledWithThis)),
)
.whose(Players::You);

static MATCHING_EXILED: Objects = Objects::Matching(
    &Objects::ExiledWithThis,
    Filter::SameNameAs(&Objects::TriggeredOn),
);

static PUT_ONE_TO_HAND: Effect = sequence(&[
    choose(you(), MATCHING_EXILED, Prompt::new(Purpose::Choose).most(1)),
    return_to_hand(those()),
]);

pub static CARD: CardDef = Printed::SearchTheCity
    .abilities(&[
        when_enters(&exile_linked(top_of_library(&you(), 5))),
        Ability::triggered(&PLAYS_SAME_NAME).effect(&sequence(&[
            may(you(), &PUT_ONE_TO_HAND),
            if_then(
                Condition::Compare(
                    Amount::Count(&Objects::ExiledWithThis),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &sequence(&[sacrifice(this()), if_then(if_you_do(), &extra_turn(you()))]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
