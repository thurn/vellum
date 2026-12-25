// Generated from the card store by `just card header`: notes go below the end marker.
//! Krile Baldesion {W}{U}
//! Legendary Creature — Dwarf Wizard, 2/1
//!
//! Lifelink
//! Trace Aether — Whenever you cast a noncreature spell, you may return target creature card with
//! mana value equal to that spell's mana value from your graveyard to your hand. Do this only once
//! each turn.
// End of the generated card header.
// Provisional (unread 184a23145baf, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrileBaldesion
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .do_only_once_each_turn()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
                    ),
                ]),
            ))
            .effect(&may(you(), &return_to_hand(target()))),
    ])
    .flavor_words(&[FlavorWord::new(0, "Trace Aether")])
    .card();
