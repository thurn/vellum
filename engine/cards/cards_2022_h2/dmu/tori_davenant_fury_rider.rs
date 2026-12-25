// Generated from the card store by `just card header`: notes go below the end marker.
//! Tori D'Avenant, Fury Rider {1}{R}{R}{W}
//! Legendary Creature — Human Knight, 3/3
//!
//! Vigilance, trample
//! Whenever Tori D'Avenant attacks, all other attacking creatures you control get +1/+1 until end
//! of turn. Other red attacking creatures you control gain trample until end of turn. Untap each
//! other white attacking creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ToriDavenantFuryRider
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[whenever_attacks(&sequence(&[
        modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ]))),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::RED),
                Filter::Attacking,
            ]))),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
        Effect::Untap(Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::WHITE),
            Filter::Attacking,
        ])))),
    ]))])
    .card();
