// Generated from the card store by `just card header`: notes go below the end marker.
//! Academy Researchers {1}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, you may put an Aura card from your hand onto the battlefield attached
//! to this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcademyResearchers
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Subtype(Subtype::Aura)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        for_each_object(
            those(),
            &put_onto_attached(
                &onto_battlefield(Objects::Each),
                &Filter::OneOf(&Objects::This),
            ),
        ),
    ]))])
    .card();
