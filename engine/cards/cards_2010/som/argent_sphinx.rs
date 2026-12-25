// Generated from the card store by `just card header`: notes go below the end marker.
//! Argent Sphinx {2}{U}{U}
//! Creature — Sphinx, 4/3
//!
//! Flying
//! Metalcraft — {U}: Exile this creature. Return it to the battlefield under your control at the
//! beginning of the next end step. Activate only if you control three or more artifacts.
// End of the generated card header.
// Provisional (unread 2d67735d146f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ArgentSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}")))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[exile(this()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: Some(you()),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
