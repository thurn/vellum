// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Dreadlord {3}{B}{B}
//! Creature — Zombie Elf, 3/3
//!
//! Deathtouch
//! When this creature dies, non-Elf creatures get -3/-3 until end of turn.
//! Encore {5}{B}{B} ({5}{B}{B}, Exile this card from your graveyard: For each opponent, create a
//! token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the
//! beginning of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishDreadlord
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Elf)),
            ])),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        )),
        Ability::encore(
            mana("{5}{B}{B}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(2))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
