// Generated from the card store by `just card header`: notes go below the end marker.
//! Boiling Rock Rioter {2}{B}
//! Creature — Human Rogue Ally, 3/3
//!
//! Firebending 1 (Whenever this creature attacks, add {R}. This mana lasts until end of combat.)
//! Tap an untapped Ally you control: Exile target card from a graveyard.
//! Whenever this creature attacks, you may cast an Ally spell from among cards you own exiled with
//! this creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoilingRockRioter
    .abilities(&[
        firebending(1),
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::Subtype(Subtype::Ally),
                other: false,
                measure: Measure::Count(1),
            },
        )]))
        .target(&TargetSpec::graveyard_card(Filter::Any))
        .effect(&exile_linked(target())),
        Ability::triggered(&Trigger::ATTACKS).effect(&Effect::MayCast {
            player: you(),
            card: matching(
                &Objects::ExiledWithThis,
                Filter::All(&[Filter::Subtype(Subtype::Ally), Filter::Owned(&Players::You)]),
            ),
            free: false,
            free_below: None,
            copy: false,
            face: CastFace::Up,
            within_x: false,
        }),
    ])
    .card();
