// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Grave-Reaver {6}{B}{G}
//! Creature — Dragon, 7/6
//!
//! Flying
//! Whenever this creature enters or attacks, mill three cards.
//! Whenever one or more creature cards are put into your graveyard from your library, put one of
//! them onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = mill(you(), 3);
const CREATURES_MILLED: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Library),
    },
    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
)
.whose(Players::You)
.batched();

pub static CARD: CardDef = Printed::ColossalGraveReaver
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::triggered(&CREATURES_MILLED).effect(&sequence(&[
            choose(
                you(),
                Objects::TriggeredOn,
                Prompt::new(Purpose::Choose).most(1),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ])),
    ])
    .card();
