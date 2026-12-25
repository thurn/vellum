// Generated from the card store by `just card header`: notes go below the end marker.
//! Steel Seraph {6}
//! Artifact Creature — Angel, 5/4
//!
//! Prototype {1}{W}{W} — 3/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Flying
//! At the beginning of combat on your turn, target creature you control gains your choice of
//! flying, vigilance, or lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] =
    &[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify_by_choice(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            )),
    ];
const FACE: Face = Printed::SteelSeraph
    .keywords(Keywords::FLYING)
    .abilities(ABILITIES);

pub static CARD: CardDef = card(Card::SteelSeraph, &[FACE, FACE.prototyped()]);
