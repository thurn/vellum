// Generated from the card store by `just card header`: notes go below the end marker.
//! Conqueror's Galleon {4}
//! Artifact — Vehicle, 2/10
//!
//! When this Vehicle attacks, exile it at end of combat, then return it to the battlefield
//! transformed under your control.
//! Crew 4 (Tap any number of creatures you control with total power 4 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
//!
//! Conqueror's Foothold
//! Land
//!
//! (Transforms from Conqueror's Galleon.)
//! {T}: Add {C}.
//! {2}, {T}: Draw a card, then discard a card.
//! {4}, {T}: Draw a card.
//! {6}, {T}: Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ConquerorsGalleon,
    PrintedShape::ConquerorsGalleon,
    &[
        Printed::ConquerorsGalleon
            .abilities(&[
                Ability::triggered(&Trigger::ATTACKS).effect(&delay(1)),
                Ability::triggered(
                    &Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next(),
                )
                .effect(&sequence(&[
                    exile(this()),
                    return_transformed_under(those(), you()),
                ])),
                Ability::crew(4),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::ConquerorsFoothold.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
                .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
            Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
                .target(&TargetSpec::graveyard_card(Filter::Owned(&Players::You)))
                .effect(&return_to_hand(target())),
        ]),
    ],
);
