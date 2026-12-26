// Generated from the card store by `just card header`: notes go below the end marker.
//! Kick in the Door {R}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature. That creature gains haste until end of turn and can't be
//! blocked by Walls this turn. Venture into the dungeon. (Enter the first room or advance to the
//! next room.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KickInTheDoor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                change_rule(
                    &blocked_by(
                        target(),
                        BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
                    ),
                    Duration::EndOfTurn,
                ),
            ]),
            venture(you()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
