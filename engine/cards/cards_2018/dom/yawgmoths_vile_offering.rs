// Generated from the card store by `just card header`: notes go below the end marker.
//! Yawgmoth's Vile Offering {4}{B}
//! Legendary Sorcery
//!
//! (You may cast a legendary sorcery only if you control a legendary creature or planeswalker.)
//! Put up to one target creature or planeswalker card from a graveyard onto the battlefield under
//! your control. Destroy up to one target creature or planeswalker. Exile Yawgmoth's Vile Offering.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = Printed::YawgmothsVileOffering
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::GraveyardCard, CREATURE_OR_PLANESWALKER),
            TargetSpec::up_to_one(TargetKind::Permanent, CREATURE_OR_PLANESWALKER),
        ])
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(target(), you())),
            destroy(nth_target(1)),
            exile(this()),
        ]))])
    .card();
