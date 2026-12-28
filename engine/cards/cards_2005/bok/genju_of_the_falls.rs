// Generated from the card store by `just card header`: notes go below the end marker.
//! Genju of the Falls {U}
//! Enchantment — Aura
//!
//! Enchant Island
//! {2}: Enchanted Island becomes a 3/2 blue Spirit creature with flying until end of turn. It's
//! still a land.
//! When enchanted Island is put into a graveyard, you may return this card from your graveyard to
//! your hand.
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

pub static CARD: CardDef = Printed::GenjuOfTheFalls
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Island))),
        Ability::activated(Cost::of(mana("{2}"), &[])).effect(&modify(
            Objects::AttachedTo,
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::SetColors(Colors::BLUE),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(2)),
                Modification::AddKeywords(Keywords::FLYING),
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
