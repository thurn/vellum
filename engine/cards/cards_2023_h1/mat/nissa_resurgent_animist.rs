// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Resurgent Animist {2}{G}
//! Legendary Creature — Elf Scout, 3/3
//!
//! Landfall — Whenever a land you control enters, add one mana of any color. Then if this is the
//! second time this ability has resolved this turn, reveal cards from the top of your library until
//! you reveal an Elf or Elemental card. Put that card into your hand and the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread fbfaa2d65ca5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::NissaResurgentAnimist
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            add_mana_of_one_color(you(), Amount::Fixed(1)),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(2),
                ),
                &reveal_until_then(
                    you(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Elf),
                        Filter::Subtype(Subtype::Elemental),
                    ]),
                    &Revealed {
                        found: PutTo::Hand { reveal: false },
                        rest: LibraryRest::Bottom(LibraryOrder::Random),
                        matches: 1,
                    },
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
