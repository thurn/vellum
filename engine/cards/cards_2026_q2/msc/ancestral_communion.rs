// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Communion {1}{G}
//! Sorcery
//!
//! When you cast this spell while you control your commander, copy this spell. You may choose a new
//! target for the copy.
//! Return target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONTROL_YOUR_COMMANDER: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Commander,
            Filter::Owned(&Players::You),
            Filter::Whose(&Players::You),
        ]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::AncestralCommunion
    .abilities(&[
        Trigger::CAST
            .while_(&CONTROL_YOUR_COMMANDER)
            .on_the_stack()
            .effect(&copy_spell(Objects::This)),
        Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ])))
            .effect(&return_to_hand(target())),
    ])
    .card();
