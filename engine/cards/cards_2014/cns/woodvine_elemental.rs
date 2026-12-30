// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodvine Elemental {4}{G}{W}
//! Creature — Elemental, 4/4
//!
//! Trample
//! Parley — Whenever this creature attacks, each player reveals the top card of their library. For
//! each nonland card revealed this way, attacking creatures you control get +1/+1 until end of
//! turn. Then each player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards revealed that are no lands, counted before the draws make each a new object (see
/// CR 400.7).
static NONLANDS: Objects = matching(&Objects::RevealedBy(&Players::EachPlayer), nonland());

pub static CARD: CardDef = Printed::WoodvineElemental
    .keywords(Keywords::TRAMPLE)
    .abilities(&[whenever_attacks(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
                Filter::Whose(&Players::You),
            ])),
            &[Modification::plus_pt_by(
                &Amount::Count(&NONLANDS),
                &Amount::Count(&NONLANDS),
            )],
            Duration::EndOfTurn,
        ),
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card();
