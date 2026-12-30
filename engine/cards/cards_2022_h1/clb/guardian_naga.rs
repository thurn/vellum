// Generated from the card store by `just card header`: notes go below the end marker.
//! Guardian Naga {5}{W}{W}
//! Creature — Snake, 5/6
//!
//! Vigilance
//! During your turn, prevent all damage that would be dealt to this creature.
//!
//! Banishing Coils {2}{W}
//! Instant — Adventure
//!
//! Exile target artifact or enchantment. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = card_with_shape(
    Card::GuardianNaga,
    PrintedShape::GuardianNaga,
    &[
        Printed::GuardianNaga
            .keywords(Keywords::VIGILANCE)
            .abilities(&[Ability::replacing(&Replacement {
                replaces: Replaced::Damage(&DamageMatch {
                    source: Filter::Any,
                    to: Some(Recipients::Permanents(Objects::This)),
                    combat: None,
                }),
                rewrite: Rewrite::PreventAll,
            })
            .only_if(&Condition::TurnOf(Players::You))]),
        Printed::BanishingCoils.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            ))
            .effect(&exile(target()))]),
    ],
);
