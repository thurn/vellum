// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Life's Web {6}{G}{G}{G}
//! Legendary Creature — Spirit, 8/8
//!
//! Myojin of Life's Web enters with a divinity counter on it if you cast it from your hand.
//! Myojin of Life's Web has indestructible as long as it has a divinity counter on it.
//! Remove a divinity counter from Myojin of Life's Web: Put any number of creature cards from your
//! hand onto the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CAST_FROM_YOUR_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);

pub static CARD: CardDef = Printed::MyojinOfLifesWeb
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Divinity,
            &Amount::Fixed(1),
        ))
        .only_if(&CAST_FROM_YOUR_HAND),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(
                Objects::This,
                with_counter(CounterKind::Divinity),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Divinity)])).effect(
            &sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
                    Prompt::new(Purpose::Look)
                        .any_number()
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
