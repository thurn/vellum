// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Project {3}{G}
//! Enchantment
//!
//! Whenever a nontoken creature you control enters, if it doesn't have the same name as another
//! creature you control or a creature card in your graveyard, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_OF_YOURS: Filter = Filter::All(&[creature(), yours(), nontoken()]);
const ONE_OF_YOURS_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(NONTOKEN_OF_YOURS),
);
static THE_ENTRANT: Objects = Objects::TriggeredOn;
static TWIN_OF_YOURS: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::SameNameAs(&THE_ENTRANT),
    Filter::Not(&Filter::OneOf(&THE_ENTRANT)),
]));
static TWIN_IN_GRAVEYARD: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::All(&[creature(), Filter::SameNameAs(&THE_ENTRANT)]),
);

pub static CARD: CardDef = Printed::GuardianProject
    .abilities(&[Ability::triggered(&ONE_OF_YOURS_ENTERS)
        .only_if(&Condition::All(&[
            Condition::Compare(
                Amount::Count(&TWIN_OF_YOURS),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
            Condition::Compare(
                Amount::Count(&TWIN_IN_GRAVEYARD),
                Comparison::Equal,
                Amount::Fixed(0),
            ),
        ]))
        .effect(&draw(you(), 1))])
    .card();
