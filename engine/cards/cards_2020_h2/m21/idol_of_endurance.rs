// Generated from the card store by `just card header`: notes go below the end marker.
//! Idol of Endurance {2}{W}
//! Artifact
//!
//! When this artifact enters, exile all creature cards with mana value 3 or less from your
//! graveyard until this artifact leaves the battlefield.
//! {1}{W}, {T}: Until end of turn, you may cast a creature spell from among cards exiled with this
//! artifact without paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IdolOfEndurance
    .abilities(&[
        when_enters(&exile_until_this_leaves(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[creature(), mana_value_at_most(3)]),
        ))),
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&permit_cast(
            you(),
            Objects::ExiledWithThis,
            Duration::EndOfTurn,
            CastTerms::FREE.spells(&creature()).once(),
        )),
    ])
    .card();
