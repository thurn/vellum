// Generated from the card store by `just card header`: notes go below the end marker.
//! Quillmane Baku {4}{U}
//! Creature — Spirit, 3/3
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! {1}, {T}, Remove X ki counters from this creature: Return target creature with mana value X or
//! less to its owner's hand.
// End of the generated card header.
// Provisional (unread 506c7ac429be, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuillmaneBaku
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1))),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove_x(CounterKind::Ki)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most_x()]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
