// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodcaller Automaton {10}
//! Artifact Creature — Construct, 8/8
//!
//! Prototype {2}{G}{G} — 3/3 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! When this creature enters, if you cast it, untap target land you control. It becomes a Treefolk
//! creature with haste and base power and toughness equal to this creature's power and toughness.
//! It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FACE: Face = Printed::WoodcallerAutomaton.abilities(&[Ability::triggered(&Trigger::ENTERS)
    .only_if(&Condition::Cast(Objects::This))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
    ))
    .effect(&sequence(&[
        Effect::Untap(target()),
        modify(
            target(),
            &[
                Modification::SetBasePt(&Amount::Power(this()), &Amount::Toughness(this())),
                Modification::AddKeywords(Keywords::HASTE),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Treefolk),
            ],
            Duration::Indefinite,
        ),
        modify(
            target(),
            &[Modification::AddTypes(Types::LAND)],
            Duration::Indefinite,
        ),
    ]))]);

pub static CARD: CardDef = card(Card::WoodcallerAutomaton, &[FACE, FACE.prototyped()]);
