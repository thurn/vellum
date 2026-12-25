// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldsoul's Rage {X}{R}{G}
//! Sorcery
//!
//! Worldsoul's Rage deals X damage to any target. Put up to X land cards from your hand and/or
//! graveyard onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const IN_HAND: Objects = cards_in(Zone::Hand, &Players::You, Filter::Types(Types::LAND));

const IN_GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Types(Types::LAND));

pub static CARD: CardDef = Printed::WorldsoulsRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            Effect::ChooseCards {
                player: you(),
                among: Objects::And(&IN_HAND, &IN_GRAVEYARD),
                count: Amount::X,
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
            },
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: Some(Players::You),
                tapped: true,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[],
                changed: &[],
            }),
        ]))])
    .card();
