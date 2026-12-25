// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Condemnation {2}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying, vigilance
//! {2}{W}, {T}: Exile another target creature. Return that card to the battlefield under its
//! owner's control at the beginning of the next end step.
//! {2}{W}, {T}, Exert this creature: Exile another target creature until this creature leaves the
//! battlefield. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread 0573a92d6892, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfCondemnation
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP, CostPart::EXERT]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&exile_until_this_leaves(target())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
