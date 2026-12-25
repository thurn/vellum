// Generated from the card store by `just card header`: notes go below the end marker.
//! Barad-dûr
//! Legendary Land
//!
//! Barad-dûr enters tapped unless you control a legendary creature.
//! {T}: Add {B}.
//! {X}{X}{B}, {T}: Amass Orcs X. Activate only if a creature died this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BaradDur
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{X}{X}{B}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&Effect::Amass {
                player: you(),
                army: crate::tokens::ORCS,
                count: Amount::X,
            }),
    ])
    .card()
    .creating(&[&crate::tokens::ORC_ARMY]);
