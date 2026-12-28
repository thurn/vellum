// Generated from the card store by `just card header`: notes go below the end marker.
//! Genju of the Realm {W}{U}{B}{R}{G}
//! Legendary Enchantment — Aura
//!
//! Enchant land
//! {2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample until end of turn.
//! It's still a land.
//! When enchanted land is put into a graveyard, you may return Genju of the Realm from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Someone who took control of this Aura has it in no graveyard of theirs.
const fn return_if_yours() -> Effect {
    if_then(
        Condition::Is(this_card_in_graveyard(), Filter::Owned(&Players::You)),
        &const { may(you(), &const { return_to_hand(this_card_in_graveyard()) }) },
    )
}

pub static CARD: CardDef = Printed::GenjuOfTheRealm
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::activated(Cost::of(mana("{2}"), &[])).effect(&modify(
            Objects::AttachedTo,
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSupertypes(Supertypes::LEGENDARY),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::SetBasePt(&Amount::Fixed(8), &Amount::Fixed(12)),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&return_if_yours()),
    ])
    .card();
