// Generated from the card store by `just card header`: notes go below the end marker.
//! Mysterious Limousine {3}{W}{W}
//! Artifact — Vehicle, 4/4
//!
//! Whenever this Vehicle enters or attacks, exile up to one other target creature until this
//! Vehicle leaves the battlefield. If a creature is put into exile this way, return each other card
//! exiled with this Vehicle to the battlefield under its owner's control.
//! Crew 2
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CREATURE: TargetSpec =
    TargetSpec::up_to_one(TargetKind::Permanent, creature()).other();

static TAKE_ABOARD: Effect = sequence(&[
    exile_until_this_leaves(target()),
    if_then(
        if_you_do(),
        &return_to_battlefield(Objects::ExceptThose(&Objects::ExiledWithThis)),
    ),
]);

pub static CARD: CardDef = Printed::MysteriousLimousine
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&OTHER_CREATURE)
            .effect(&TAKE_ABOARD),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&OTHER_CREATURE)
            .effect(&TAKE_ABOARD)
            .in_paragraph_before(),
        Ability::crew(2),
    ])
    .card();
