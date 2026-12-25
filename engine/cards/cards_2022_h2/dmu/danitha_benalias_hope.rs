// Generated from the card store by `just card header`: notes go below the end marker.
//! Danitha, Benalia's Hope {4}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! First strike, vigilance, lifelink
//! When Danitha enters, you may put an Aura or Equipment card from your hand or graveyard onto the
//! battlefield attached to Danitha.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GEAR: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Subtype(Subtype::Equipment),
]);

pub static CARD: CardDef = Printed::DanithaBenaliasHope
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            Objects::And(
                &cards_in(Zone::Hand, &Players::You, GEAR),
                &cards_in(Zone::Graveyard, &Players::You, GEAR),
            ),
            Prompt::new(Purpose::Choose)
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
