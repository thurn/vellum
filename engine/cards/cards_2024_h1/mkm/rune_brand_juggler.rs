// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune-Brand Juggler {B}{R}
//! Creature — Human Shaman, 2/2
//!
//! When this creature enters, suspect up to one target creature you control. (A suspected creature
//! has menace and can't block.)
//! {3}{B}{R}, Sacrifice a suspected creature: Target creature gets -5/-5 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneBrandJuggler
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(target()),
        )))
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        )),
        Ability::activated(Cost::of(
            mana("{3}{B}{R}"),
            &[CostPart::sacrifice(Filter::All(&[
                Filter::Suspected,
                creature(),
            ]))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-5, -5)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
