// Generated from the card store by `just card header`: notes go below the end marker.
//! Ishgard, the Holy See
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {W}.
//!
//! Faith & Grief {3}{W}{W}
//! Sorcery — Adventure
//!
//! Return up to two target artifact and/or enchantment cards from your graveyard to your hand.
//! (Then exile this card. You may play the land later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::IshgardTheHolySee,
    PrintedShape::IshgardTheHolySee,
    &[
        Printed::IshgardTheHolySee.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
        Printed::FaithGrief.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
                    yours(),
                ]),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
