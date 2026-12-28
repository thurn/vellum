// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderstaff {3}
//! Artifact
//!
//! As long as this artifact is untapped, if a creature would deal combat damage to you, prevent 1
//! of that damage.
//! {2}, {T}: Attacking creatures get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static COMBAT_FROM_CREATURES: DamageMatch = DamageMatch {
    source: Filter::Types(Types::CREATURE),
    to: Some(Recipients::Players(Players::You)),
    combat: Some(true),
};

pub static CARD: CardDef = Printed::Thunderstaff
    .abilities(&[
        Ability::replacing(&Replacement::prevents_some_damage(
            &COMBAT_FROM_CREATURES,
            1,
        ))
        .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
