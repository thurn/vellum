// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb Fortress
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {2}{B}{B}{B}, {T}, Exile this land: Mill four cards, then return a creature card from your
//! graveyard to the battlefield. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombFortress
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(
            mana("{2}{B}{B}{B}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            mill(you(), 4),
            choose(
                you(),
                cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            return_to_battlefield(those()),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
