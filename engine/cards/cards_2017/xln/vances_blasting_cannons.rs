// Generated from the card store by `just card header`: notes go below the end marker.
//! Vance's Blasting Cannons {3}{R}
//! Legendary Enchantment
//!
//! At the beginning of your upkeep, exile the top card of your library. If it's a nonland card, you
//! may cast that card this turn.
//! Whenever you cast your third spell in a turn, you may transform Vance's Blasting Cannons.
//!
//! Spitfire Bastion
//! Legendary Land
//!
//! (Transforms from Vance's Blasting Cannons.)
//! {T}: Add {R}.
//! {2}{R}, {T}: Spitfire Bastion deals 3 damage to any target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::VancesBlastingCannons,
    PrintedShape::VancesBlastingCannons,
    &[
        Printed::VancesBlastingCannons.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(
                &[
                    exile(top_of_library(&you(), 1)),
                    if_then(
                        Condition::Is(those(), nonland()),
                        &permit_cast(
                            you(),
                            those(),
                            Duration::EndOfTurn,
                            CastTerms::PLAIN.worded_this_turn(),
                        ),
                    ),
                ],
            )),
            Ability::triggered(
                &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(3)),
            )
            .effect(&may(you(), &transform(this()))),
        ]),
        Printed::SpitfireBastion.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
            Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(3)),
        ]),
    ],
);
