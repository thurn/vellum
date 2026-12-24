// Generated from the card store by `just card header`: notes go below the end marker.
//! Umara Wizard {4}{U}
//! Creature — Merfolk Wizard, 4/3
//!
//! Whenever you cast an instant, sorcery, or Wizard spell, this creature gains flying until end of
//! turn.
//!
//! Umara Skyfalls
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U}.
// End of the generated card header.
// Provisional (unread 988909526ac7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
            Filter::Subtype(Subtype::Wizard),
        ])
    },
);

pub static CARD: CardDef = card_with_shape(
    Card::UmaraWizard,
    PrintedShape::UmaraWizard,
    &[
        Printed::UmaraWizard.abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))]),
        Printed::UmaraSkyfalls.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
    ],
);
