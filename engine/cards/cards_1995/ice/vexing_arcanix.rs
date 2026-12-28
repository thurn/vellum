// Generated from the card store by `just card header`: notes go below the end marker.
//! Vexing Arcanix {4}
//! Artifact
//!
//! {3}, {T}: Target player chooses a card name, then reveals the top card of their library. If that
//! card has the chosen name, that player puts it into their hand. Otherwise, they put it into their
//! graveyard and this artifact deals 2 damage to them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;
pub static CARD: CardDef = Printed::VexingArcanix
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                choose_value(target_player(), ChosenKind::CardName),
                reveal(top_of_library(&Players::Target(SpecIx::new(0)), 1)),
                if_else(
                    Condition::HasChosenName(those()),
                    &return_to_hand(those()),
                    &sequence(&[
                        Effect::PutIntoGraveyard(those()),
                        deal_damage_to(target_player(), 2),
                    ]),
                ),
            ]))],
    )
    .card();
