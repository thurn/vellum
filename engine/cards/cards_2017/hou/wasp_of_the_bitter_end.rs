// Generated from the card store by `just card header`: notes go below the end marker.
//! Wasp of the Bitter End {1}{B}
//! Creature — Insect Horror, 2/1
//!
//! Flying
//! Whenever you cast a Bolas planeswalker spell, you may sacrifice this creature. If you do,
//! destroy target creature.
// End of the generated card header.
// Provisional (unread 656d22ff5d71, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Subtype(Subtype::Bolas),
        ])
    },
);

pub static CARD: CardDef = Printed::WaspOfTheBitterEnd
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &destroy(target())),
        ]))])
    .card();
