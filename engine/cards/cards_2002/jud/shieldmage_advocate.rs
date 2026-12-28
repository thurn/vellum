// Generated from the card store by `just card header`: notes go below the end marker.
//! Shieldmage Advocate {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! {T}: Return target card from an opponent's graveyard to their hand. Prevent all damage that
//! would be dealt to any target this turn by a source of your choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShieldmageAdvocate
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ),
            TargetSpec::any_target(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            prevent_all_from_chosen_source(Recipients::target(vellum_card::SpecIx::new(1))),
        ]))])
    .card();
