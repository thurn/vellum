// Generated from the card store by `just card header`: notes go below the end marker.
//! Morkrut Banshee {3}{B}{B}
//! Creature — Spirit, 4/4
//!
//! Morbid — When this creature enters, if a creature died this turn, target creature gets -4/-4
//! until end of turn.
// End of the generated card header.
// Provisional (unread 01df371d4b53, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorkrutBanshee
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-4, -4)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();
