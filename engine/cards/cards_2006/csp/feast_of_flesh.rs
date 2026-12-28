// Generated from the card store by `just card header`: notes go below the end marker.
//! Feast of Flesh {B}
//! Sorcery
//!
//! Feast of Flesh deals X damage to target creature and you gain X life, where X is 1 plus the
//! number of cards named Feast of Flesh in all graveyards.
// End of the generated card header.
// Provisional (unread a03ba2a7eba3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeastOfFlesh
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Plus(
                    1,
                    &Amount::Count(&Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::Named("Feast of Flesh"),
                    }),
                ),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Plus(
                    1,
                    &Amount::Count(&Objects::All {
                        zone: Zone::Graveyard,
                        filter: Filter::Named("Feast of Flesh"),
                    }),
                ),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
