// Generated from the card store by `just card header`: notes go below the end marker.
//! Karn, Living Legacy {4}
//! Legendary Planeswalker — Karn, loyalty 4
//!
//! +1: Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be
//! spent to cast a nonartifact spell.")
//! −1: Pay any amount of mana. Look at that many cards from the top of your library, then put one
//! of those cards into your hand and the rest on the bottom of your library in a random order.
//! −7: You get an emblem with "Tap an untapped artifact you control: This emblem deals 1 damage to
//! any target."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::KarnLivingLegacy
    .abilities(&[
        Ability::loyalty(1).effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        Ability::loyalty(-1).effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            dig_looking(
                you(),
                Amount::ThatMany,
                taken_into_hand(1),
                LibraryRest::Bottom(LibraryOrder::Random),
            ),
        ])),
        Ability::loyalty(-7).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&POWERSTONE, &EMBLEM]);

/// "Tap an untapped artifact you control": no {T}, so one that just arrived can pay it.
const TAP_AN_ARTIFACT: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Tap,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::Types(Types::ARTIFACT),
        other: false,
        measure: Measure::Count(1),
    },
)]);

pub static EMBLEM: CardDef = card(
    "Karn, Living Legacy Emblem",
    &[Face::EMPTY.abilities(&[Ability::activated(TAP_AN_ARTIFACT)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])],
);
