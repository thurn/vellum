// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Innistrad {4}{B}{B}
//! Creature — Avatar, 6/6
//!
//! Deathtouch
//! {3}{B}{B}: Return up to three target creature cards from your graveyard to your hand.
//! {3}{B}{B}, Exile this card from your graveyard: Return up to three target creature cards from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 28f2958c1fba, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulOfInnistrad
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}{B}{B}")))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(
            mana("{3}{B}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card();
