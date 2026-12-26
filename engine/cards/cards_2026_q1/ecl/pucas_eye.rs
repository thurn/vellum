// Generated from the card store by `just card header`: notes go below the end marker.
//! Puca's Eye {2}
//! Artifact
//!
//! When this artifact enters, draw a card, then choose a color. This artifact becomes the chosen
//! color.
//! {3}, {T}: Draw a card. Activate only if there are five colors among permanents you control.
// End of the generated card header.
// Provisional (unread 63bf1ad4af95, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PucasEye
    .abilities(&[
        when_enters(&sequence(&[
            draw(you(), 1),
            choose_value(you(), ChosenKind::Color),
            modify(
                this(),
                &[Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                }],
                Duration::Indefinite,
            ),
        ])),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
                Comparison::Equal,
                Amount::Fixed(5),
            ))
            .effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name)])])
    .card();
