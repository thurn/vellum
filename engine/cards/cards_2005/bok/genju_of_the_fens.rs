// Generated from the card store by `just card header`: notes go below the end marker.
//! Genju of the Fens {B}
//! Enchantment — Aura
//!
//! Enchant Swamp
//! {2}: Until end of turn, enchanted Swamp becomes a 2/2 black Spirit creature with "{B}: This
//! creature gets +1/+1 until end of turn." It's still a land.
//! When enchanted Swamp is put into a graveyard, you may return this card from your graveyard to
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

pub static CARD: CardDef = Printed::GenjuOfTheFens
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Swamp))),
        Ability::activated(Cost::of(mana("{2}"), &[])).effect(&modify(
            Objects::AttachedTo,
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::SetColors(Colors::BLACK),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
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
        Ability::activated(Cost::of(mana("{B}"), &[])).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
