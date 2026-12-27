// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrent of Souls {4}{B/R}
//! Sorcery
//!
//! Return up to one target creature card from your graveyard to the battlefield if {B} was spent to
//! cast this spell. Creatures target player controls get +2/+0 and gain haste until end of turn if
//! {R} was spent to cast this spell. (Do both if {B}{R} was spent.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorrentOfSouls
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            if_then(
                Condition::SpentMana(mana("{B}")),
                &return_to_battlefield(target()),
            ),
            if_then(
                Condition::SpentMana(mana("{R}")),
                &modify(
                    permanents_controlled_by(&nth_target_player(1), Filter::Types(Types::CREATURE)),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
