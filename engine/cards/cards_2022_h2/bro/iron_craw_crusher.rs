// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron-Craw Crusher {7}
//! Artifact Creature — Wurm, 4/6
//!
//! Prototype {2}{G}{G} — 2/5 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Whenever this creature attacks, target attacking creature gets +X/+0 until end of turn, where X
//! is this creature's power.
// End of the generated card header.
// Provisional (unread 3de20ad8587d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[Ability::triggered(&Trigger::ATTACKS)
    .where_x()
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
    ))
    .effect(&modify(
        target(),
        &[Modification::plus_pt_by(
            &Amount::Power(Objects::This),
            &Amount::Fixed(0),
        )],
        Duration::EndOfTurn,
    ))];
const FACE: Face = Printed::IronCrawCrusher.abilities(ABILITIES);

pub static CARD: CardDef = card(Card::IronCrawCrusher, &[FACE, FACE.prototyped()]);
