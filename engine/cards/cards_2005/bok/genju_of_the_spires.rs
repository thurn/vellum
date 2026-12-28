// Generated from the card store by `just card header`: notes go below the end marker.
//! Genju of the Spires {R}
//! Enchantment — Aura
//!
//! Enchant Mountain
//! {2}: Enchanted Mountain becomes a 6/1 red Spirit creature until end of turn. It's still a land.
//! When enchanted Mountain is put into a graveyard, you may return this card from your graveyard to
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

pub static CARD: CardDef = Printed::GenjuOfTheSpires
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Mountain))),
        Ability::activated(Cost::of(mana("{2}"), &[])).effect(&modify(
            Objects::AttachedTo,
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::SetColors(Colors::RED),
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(1)),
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
