// Generated from the card store by `just card header`: notes go below the end marker.
//! Distracting Geist {2}{W}
//! Creature — Spirit, 2/1
//!
//! Whenever this creature attacks, tap target creature defending player controls.
//! Disturb {4}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Clever Distraction
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever this creature attacks, tap target creature defending player
//! controls."
//! If Clever Distraction would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DistractingGeist,
    PrintedShape::DistractingGeist,
    &[
        Printed::DistractingGeist
            .abilities(&[Ability::triggered(&Trigger::ATTACKS)
                .target(
                    &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                        .that_player_controls(),
                )
                .effect(&Effect::Tap(target()))])
            .casting(&[CastingOption::Disturb(mana("{4}{W}"))]),
        Printed::CleverDistraction
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Clever Distraction"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{4}{W}"))])
            .grants(&[Ability::triggered(&Trigger::ATTACKS)
                .target(
                    &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                        .that_player_controls(),
                )
                .effect(&Effect::Tap(target()))]),
    ],
);
