// Generated from the card store by `just card header`: notes go below the end marker.
//! Foster {2}{G}{G}
//! Enchantment
//!
//! Whenever a creature you control dies, you may pay {1}. If you do, reveal cards from the top of
//! your library until you reveal a creature card. Put that card into your hand and the rest into
//! your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Foster
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(
            if_you_do(),
            &reveal_until_then(
                you(),
                Filter::Types(Types::CREATURE),
                &Revealed {
                    found: PutTo::Hand { reveal: false },
                    rest: LibraryRest::Graveyard,
                    matches: 1,
                },
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
