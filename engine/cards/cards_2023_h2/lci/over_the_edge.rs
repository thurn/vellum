// Generated from the card store by `just card header`: notes go below the end marker.
//! Over the Edge {1}{G}
//! Sorcery
//!
//! Choose one —
//! • Destroy target artifact or enchantment.
//! • Target creature you control explores, then it explores again. (Reveal the top card of your
//! library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on that
//! creature, then put the card back or put it into your graveyard. Then repeat this process.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverTheEdge
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(
                Types::ARTIFACT.union(Types::ENCHANTMENT),
            ))],
        ),
        Mode::new(
            &sequence(&[explore(target()), explore(target())]),
            &[TargetSpec::permanent(creature_you_control())],
        ),
    ]))])
    .card();
