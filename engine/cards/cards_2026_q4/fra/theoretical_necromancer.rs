// Generated from the card store by `just card header`: notes go below the end marker.
//! Theoretical Necromancer {2}{B}
//! Creature — Vampire Warlock, 4/1
//!
//! {3}{B}, Exile this card from your graveyard: Return another target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread a49ce9febee2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheoreticalNecromancer
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{B}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .target(
        &TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        )
        .other(),
    )
    .effect(&return_to_hand(target()))])
    .card();
