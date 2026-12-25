// Generated from the card store by `just card header`: notes go below the end marker.
//! Gempalm Incinerator {2}{R}
//! Creature — Goblin, 2/1
//!
//! Cycling {1}{R} ({1}{R}, Discard this card: Draw a card.)
//! When you cycle this card, you may have it deal X damage to target creature, where X is the
//! number of Goblins on the battlefield.
// End of the generated card header.
// Provisional (unread 75645e7554a0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GempalmIncinerator
    .abilities(&[
        Ability::cycling(mana("{1}{R}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Goblin))),
                },
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
