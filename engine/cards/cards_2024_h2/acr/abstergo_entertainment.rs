// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstergo Entertainment
//! Legendary Land
//!
//! {T}: Add {C}.
//! {1}, {T}: Add one mana of any color.
//! {3}, {T}, Exile Abstergo Entertainment: Return up to one target historic card from your
//! graveyard to your hand, then exile all graveyards. (Artifacts, legendaries, and Sagas are
//! historic.)
// End of the generated card header.
// Provisional (unread 782110a95288, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbstergoEntertainment
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Whose(&Players::You), Filter::Historic]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            exile(Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Any,
            }),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
