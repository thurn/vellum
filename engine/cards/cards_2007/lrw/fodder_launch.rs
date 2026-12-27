// Generated from the card store by `just card header`: notes go below the end marker.
//! Fodder Launch {3}{B}
//! Kindred Sorcery — Goblin
//!
//! As an additional cost to cast this spell, sacrifice a Goblin.
//! Target creature gets -5/-5 until end of turn. Fodder Launch deals 5 damage to that creature's
//! controller.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FodderLaunch
    .additional_cost(&[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            ),
            deal_damage_to(controller_of(target()), 5),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
