// Generated from the card store by `just card header`: notes go below the end marker.
//! Monster Manual {3}{G}
//! Artifact — Book
//!
//! {1}{G}, {T}: You may put a creature card from your hand onto the battlefield.
//!
//! Zoological Study {2}{G}
//! Sorcery — Adventure
//!
//! Mill five cards, then return a creature card milled this way to your hand. (Then exile this
//! card. You may cast the artifact later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::MonsterManual,
    PrintedShape::MonsterManual,
    &[
        Printed::MonsterManual.abilities(&[Ability::activated(Cost::of(
            mana("{1}{G}"),
            &[CostPart::TAP],
        ))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]))]),
        Printed::ZoologicalStudy
            .abilities(&[Ability::spell().effect(&sequence(&[
                mill(you(), 5),
                choose(
                    you(),
                    Objects::Matching(&Objects::Those, Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);
