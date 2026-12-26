// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack's Betrayal {2}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn. If you control a Wolf or Werewolf, scry 2. (Look at the top two cards of your library,
//! then put any number of them on the bottom and the rest on top in any order.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PacksBetrayal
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
            if_then(
                exists(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    Filter::Whose(&Players::You),
                ]))),
                &scry(you(), 2),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Creature)),
        (1, Reference::It),
    ])])
    .card();
