// Generated from the card store by `just card header`: notes go below the end marker.
//! Desiccated Naga {2}{B}
//! Creature — Zombie Snake, 3/2
//!
//! {3}{B}: Target opponent loses 2 life and you gain 2 life. Activate only if you control a Liliana
//! planeswalker.
// End of the generated card header.
// Provisional (unread 60b83144d760, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesiccatedNaga
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{B}")))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Liliana),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            lose_life(target_player(), 2),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
