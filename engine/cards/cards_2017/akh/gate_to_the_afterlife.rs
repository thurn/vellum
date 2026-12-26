// Generated from the card store by `just card header`: notes go below the end marker.
//! Gate to the Afterlife {3}
//! Artifact
//!
//! Whenever a nontoken creature you control dies, you gain 1 life. Then you may draw a card. If you
//! do, discard a card.
//! {2}, {T}, Sacrifice this artifact: Search your graveyard, hand, and/or library for a card named
//! God-Pharaoh's Gift and put it onto the battlefield. If you search your library this way,
//! shuffle. Activate only if there are six or more creature cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GateToTheAfterlife
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            gain_life(you(), 1),
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::You,
                zones: &[Zone::Graveyard, Zone::Hand, Zone::Library],
                filter: Filter::Named("God-Pharaoh's Gift"),
                count: Amount::Fixed(1),
                found: Found::OntoBattlefield,
                either: true,
            })
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(6),
            )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen, Join::Stop])])
    .card();
