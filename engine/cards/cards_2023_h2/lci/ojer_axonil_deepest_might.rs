// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojer Axonil, Deepest Might {2}{R}{R}
//! Legendary Creature — God, 4/4
//!
//! Trample
//! If a red source you control would deal an amount of noncombat damage less than Ojer Axonil's
//! power to an opponent, that source deals damage equal to Ojer Axonil's power instead.
//! When Ojer Axonil dies, return it to the battlefield tapped and transformed under its owner's
//! control.
//!
//! Temple of Power
//! Land
//!
//! (Transforms from Ojer Axonil, Deepest Might.)
//! {T}: Add {R}.
//! {2}{R}, {T}: Transform this land. Activate only if red sources you controlled dealt 4 or more
//! noncombat damage this turn and only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_DAMAGE: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::NoncombatDamage(ManaColor::Red),
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = card_with_shape(
    Card::OjerAxonilDeepestMight,
    PrintedShape::OjerAxonilDeepestMight,
    &[
        Printed::OjerAxonilDeepestMight
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::replacing(&damage_at_least(
                    &DamageMatch {
                        source: Filter::All(&[yours(), Filter::Colors(Colors::RED)]),
                        to: Some(Recipients::Players(Players::EachOpponent)),
                        combat: Some(false),
                    },
                    &Amount::Power(Objects::This),
                )),
                Ability::triggered(&Trigger::DIES)
                    .effect(&return_transformed_tapped(this_card_in_graveyard())),
            ]),
        Printed::TempleOfPower.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
            Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
                .only_if(&FOUR_DAMAGE)
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
    ],
);
