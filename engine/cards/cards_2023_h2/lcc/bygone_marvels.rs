// Generated from the card store by `just card header`: notes go below the end marker.
//! Bygone Marvels {G}{G}
//! Sorcery
//!
//! Descend 8 — When you cast this spell, if there are eight or more permanent cards in your
//! graveyard, copy this spell twice. You may choose new targets for the copies.
//! Return target permanent card from your graveyard to your hand. Exile Bygone Marvels.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DESCEND_8: Condition = Condition::Compare(
    Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::Types(Types::PERMANENT),
    )),
    Comparison::AtLeast,
    Amount::Fixed(8),
);

pub static CARD: CardDef = Printed::BygoneMarvels
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .only_if(&DESCEND_8)
            .effect(&copy_spell_times(Objects::This, Amount::Fixed(2))),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[return_to_hand(target()), exile(this())])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Descend 8")])
    .card();
