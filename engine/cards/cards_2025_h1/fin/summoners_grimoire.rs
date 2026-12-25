// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoner's Grimoire {3}{G}
//! Artifact — Book Equipment
//!
//! Job select
//! Equipped creature is a Shaman in addition to its other types and has "Whenever this creature
//! attacks, you may put a creature card from your hand onto the battlefield. If that card is an
//! enchantment card, it enters tapped and attacking."
//! Abraxas — Equip {3}
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::SummonersGrimoire
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Shaman),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .flavor_words(&[FlavorWord::new(2, "Abraxas")])
    .grants(&[Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            objects: those(),
            under: None,
            tapped: true,
            linked: false,
            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
            counters: &[],
            changed: &[],
            attacking_if: Some(&Filter::Types(Types::ENCHANTMENT)),
            counters_if: None,
        }),
    ]))])
    .card()
    .creating(&[&HERO]);
