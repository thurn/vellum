// Generated from the card store by `just card header`: notes go below the end marker.
//! Monkey Cage {5}
//! Artifact
//!
//! When a creature enters, sacrifice this artifact and create X 2/2 green Monkey creature tokens,
//! where X is that creature's mana value.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static MONKEY: CardDef = unprinted_token(
    "Monkey Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Monkey]),
    Colors::GREEN,
    Some((2, 2)),
)
.card();

pub static CARD: CardDef = Printed::MonkeyCage
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .where_x()
    .effect(&sequence(&[
        sacrifice(this()),
        create_tokens_arriving(
            you(),
            &MONKEY,
            Amount::ManaValue(Objects::TriggeredOn),
            Arrival::NONE,
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&MONKEY]);
