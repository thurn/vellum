// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of Denial {2}
//! Artifact
//!
//! {T}: Look at the top card of target player's library. If it's a nonland card, you may pay 2
//! life. If you do, put it into that player's graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WandOfDenial
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            look_at(you(), top_of_library(&target_player(), 1)),
            if_then(
                Condition::CardIs(
                    top_of_library(&target_player(), 1),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ),
                &sequence(&[
                    may_pay_cost(you(), Cost::of_parts(&[CostPart::Life(2)])),
                    if_then(
                        if_you_do(),
                        &put_into_graveyard(top_of_library(&target_player(), 1)),
                    ),
                ]),
            ),
        ]))])
    .card();
