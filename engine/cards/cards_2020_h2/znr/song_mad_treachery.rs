// Generated from the card store by `just card header`: notes go below the end marker.
//! Song-Mad Treachery {3}{R}{R}
//! Sorcery
//!
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn.
//!
//! Song-Mad Ruins
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread af870487397d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::SongMadTreachery,
    PrintedShape::SongMadTreachery,
    &[
        Printed::SongMadTreachery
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
                ]))])
            .wordings(&[Wording::of(0).refers(&[
                (0, Reference::That(ReferenceNoun::Creature)),
                (1, Reference::It),
            ])]),
        Printed::SongMadRuins.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);
