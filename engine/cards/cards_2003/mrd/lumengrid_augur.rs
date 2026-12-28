// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumengrid Augur {3}{U}
//! Creature — Vedalken Wizard, 2/2
//!
//! {1}, {T}: Target player draws a card, then discards a card. If that player discards an artifact
//! card this way, untap this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumengridAugur
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 1),
                discard(target_player(), 1),
                if_then(
                    Condition::Is(Objects::Discarded, Filter::Types(Types::ARTIFACT)),
                    &Effect::Untap(this()),
                ),
            ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();
