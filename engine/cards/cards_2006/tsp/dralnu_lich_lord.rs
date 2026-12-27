// Generated from the card store by `just card header`: notes go below the end marker.
//! Dralnu, Lich Lord {3}{U}{B}
//! Legendary Creature — Zombie Wizard, 3/3
//!
//! If damage would be dealt to Dralnu, sacrifice that many permanents instead.
//! {T}: Target instant or sorcery card in your graveyard gains flashback until end of turn. The
//! flashback cost is equal to its mana cost. (You may cast that card from your graveyard for its
//! flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DralnuLichLord
    .abilities(&[
        Ability::replacing(&Replacement::damage_to_this_sacrifices()),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                    Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
                ]),
            ))
            .effect(&gain_flashback(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
