// Generated from the card store by `just card header`: notes go below the end marker.
//! Gallifrey Falls {4}{R}{R}
//! Instant
//!
//! Gallifrey Falls deals 4 damage to each creature. If a creature dealt damage this way would die
//! this turn, exile it instead.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! No More {2}{W}
//! Instant
//!
//! Any number of target creatures you control phase out.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGE: Effect = Effect::DealDamage {
    to: Recipients::Permanents(permanents(creature())),
    amount: Amount::Fixed(4),
};
const EXILE_THOSE: Effect = exile_instead_if_dies_this_turn(those());
const CREATURES: TargetSpec = TargetSpec::up_to(
    u8::MAX,
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
);
const FALLS: Face = Printed::GallifreyFalls
    .abilities(&[Ability::spell().effect(&sequence(&[DAMAGE, EXILE_THOSE]))]);
const NO_MORE: Face = Printed::NoMore.abilities(&[Ability::spell()
    .target(&CREATURES)
    .effect(&phase_out(target()))]);

pub static CARD: CardDef = card_with_shape(
    Card::GallifreyFallsNoMore,
    PrintedShape::GallifreyFalls,
    &[
        FALLS,
        NO_MORE,
        Face::fused(
            Card::GallifreyFallsNoMore,
            &FALLS,
            &NO_MORE,
            &[Ability::spell().target(&CREATURES).effect(&sequence(&[
                DAMAGE,
                EXILE_THOSE,
                phase_out(target()),
            ]))],
        ),
    ],
);
