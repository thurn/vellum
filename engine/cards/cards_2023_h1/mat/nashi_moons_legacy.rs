// Generated from the card store by `just card header`: notes go below the end marker.
//! Nashi, Moon's Legacy {B}{G}{U}
//! Legendary Creature — Rat Shaman, 3/4
//!
//! Menace, ward {1}
//! Whenever Nashi attacks, exile up to one target legendary or Rat card from your graveyard and
//! copy it. You may cast the copy. (You still pay its costs. A copy of a permanent spell becomes a
//! token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NashiMoonsLegacy
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Supertypes(Supertypes::LEGENDARY),
                        Filter::Subtype(Subtype::Rat),
                    ]),
                    yours(),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                // The copy is cast for its costs: the text does not make it free.
                Effect::MayCast {
                    player: Players::You,
                    card: those(),
                    terms: &CastTerms::PLAIN,
                    free_below: None,
                    copy: true,
                    face: CastFace::Up,
                    within_x: false,
                    any_number: false,
                    instead: None,
                },
            ])),
    ])
    .card();
