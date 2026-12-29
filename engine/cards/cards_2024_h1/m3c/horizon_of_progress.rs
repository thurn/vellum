// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon of Progress
//! Land
//!
//! {T}, Pay 1 life: Add one mana of any type that a land you control could produce.
//! {3}, {T}: You may put a land card from your hand onto the battlefield tapped.
//! {1}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static LAND_YOU_CONTROL: Filter = Filter::All(&[Filter::Types(Types::LAND), yours()]);
static TERMS: [Term; 1] = [Term::could_produce(&LAND_YOU_CONTROL)];

pub static CARD: CardDef = Printed::HorizonOfProgress
    .abilities(&[
        Ability::mana_of(Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]), &TERMS),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(those())
            }),
        ])),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
