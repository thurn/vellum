// Generated from the card store by `just card header`: notes go below the end marker.
//! Traitorous Greed {3}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. Add two mana of any one color. (The creature can attack and {T} this turn.)
// End of the generated card header.
// Phase draft bef5aa4dd9d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraitorousGreed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            add_mana_of_one_color(you(), Amount::Fixed(2)),
        ]))])
    .card();
