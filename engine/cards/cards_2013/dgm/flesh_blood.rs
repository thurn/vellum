// Generated from the card store by `just card header`: notes go below the end marker.
//! Flesh {3}{B}{G}
//! Sorcery
//!
//! Exile target creature card from a graveyard. Put X +1/+1 counters on target creature, where X is
//! the power of the card you exiled.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Blood {R}{G}
//! Sorcery
//!
//! Target creature you control deals damage equal to its power to any target.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const CREATURE_CARD: TargetSpec = TargetSpec::graveyard_card(Filter::Types(Types::CREATURE));
const YOURS: TargetSpec = TargetSpec::permanent(creature_you_control());
const EXILE: Effect = exile(target());
const COUNTERS: Effect = Effect::AddCounters {
    objects: nth_target(1),
    kind: CounterKind::PlusOne,
    count: Amount::Power(target()),
};
const fn bites(from: Objects, to: &'static Recipients) -> Effect {
    Effect::Damage(DamageInstruction::DealDamageFrom {
        from,
        to,
        amount: Amount::Power(from),
    })
}
const SECOND: Recipients = Recipients::target(SpecIx::new(1));
const FOURTH: Recipients = Recipients::target(SpecIx::new(3));
const BITE: Effect = bites(target(), &SECOND);
const FUSED_BITE: Effect = bites(nth_target(2), &FOURTH);
const FLESH: Face = Printed::Flesh.abilities(&[Ability::spell()
    .targeting(&[CREATURE_CARD, TargetSpec::creature()])
    .effect(&sequence(&[EXILE, COUNTERS]))]);
const BLOOD: Face = Printed::Blood.abilities(&[Ability::spell()
    .targeting(&[YOURS, TargetSpec::any_target()])
    .effect(&BITE)]);

pub static CARD: CardDef = card_with_shape(
    Card::FleshBlood,
    PrintedShape::Flesh,
    &[
        FLESH,
        BLOOD,
        Face::fused(
            Card::FleshBlood,
            &FLESH,
            &BLOOD,
            &[Ability::spell()
                .targeting(&[
                    CREATURE_CARD,
                    TargetSpec::creature(),
                    YOURS,
                    TargetSpec::any_target(),
                ])
                .effect(&sequence(&[EXILE, COUNTERS, FUSED_BITE]))],
        ),
    ],
);
