// Generated from the card store by `just card header`: notes go below the end marker.
//! Nocturnal Hunger {2}{B}
//! Instant
//!
//! Gift a Food (You may promise an opponent a gift as you cast this spell. If you do, they create a
//! Food token before its other effects. It's an artifact with "{2}, {T}, Sacrifice this token: You
//! gain 3 life.")
//! Destroy target creature. If the gift wasn't promised, you lose 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FOOD, GIFT_A_FOOD};

pub static CARD: CardDef = Printed::NocturnalHunger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_FOOD),
            destroy(target()),
            if_then(
                Condition::Not(&Condition::Paid(CastingKind::Gift)),
                &lose_life(you(), 2),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FOOD]);
