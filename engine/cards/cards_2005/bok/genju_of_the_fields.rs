// Generated from the card store by `just card header`: notes go below the end marker.
//! Genju of the Fields {W}
//! Enchantment — Aura
//!
//! Enchant Plains
//! {2}: Until end of turn, enchanted Plains becomes a 2/5 white Spirit creature with "Whenever this
//! creature deals damage, its controller gains that much life." It's still a land.
//! When enchanted Plains is put into a graveyard, you may return this card from your graveyard to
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

pub static CARD: CardDef = Printed::GenjuOfTheFields
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Plains))),
        Ability::activated(Cost::of(mana("{2}"), &[])).effect(&modify(
            Objects::AttachedTo,
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::SetColors(Colors::WHITE),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(5)),
                Modification::grant(0),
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
    .grants(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE).effect(&Effect::GainLife {
            player: controller_of(this()),
            amount: Amount::Carried,
        }),
    ])
    .card();
