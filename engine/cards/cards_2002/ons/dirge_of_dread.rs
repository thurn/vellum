// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirge of Dread {2}{B}
//! Sorcery
//!
//! All creatures gain fear until end of turn. (They can't be blocked except by artifact creatures
//! and/or black creatures.)
//! Cycling {1}{B} ({1}{B}, Discard this card: Draw a card.)
//! When you cycle this card, you may have target creature gain fear until end of turn.
// End of the generated card header.
// Provisional (unread 8950253adb89, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirgeOfDread
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::AddKeywords(Keywords::FEAR)],
            Duration::EndOfTurn,
        )),
        Ability::cycling(mana("{1}{B}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FEAR)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
