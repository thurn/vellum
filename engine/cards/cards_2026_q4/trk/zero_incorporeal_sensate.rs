// Generated from the card store by `just card header`: notes go below the end marker.
//! Zero, Incorporeal Sensate {1}{W/B}{W/B}
//! Legendary Artifact Creature — Medusan Scientist, 2/2
//!
//! Lifelink
//! When Zero enters, look at target opponent's hand. You may exile a nonland card from it. For as
//! long as that card remains exiled, its owner may play it. A spell cast this way costs {2} more to
//! cast.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZeroIncorporealSensate
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            look_at(you(), hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            permit_cast(
                owner_of(those()),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.costing_more(2).played(),
            ),
        ]))])
    .card();
