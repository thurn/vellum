// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Overlord {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver Mutant, 7/7
//!
//! {3}: Search your library for a Sliver card, reveal that card, put it into your hand, then
//! shuffle.
//! {3}: Gain control of target Sliver. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (unread 51c0e3164e04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SliverOverlord
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&search(
            you(),
            Filter::Subtype(Subtype::Sliver),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Sliver),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
