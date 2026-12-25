// Generated from the card store by `just card header`: notes go below the end marker.
//! Stronghold Arena {1}{B}
//! Enchantment
//!
//! Kicker {G} and/or {W} (You may pay an additional {G} and/or {W} as you cast this spell.)
//! When this enchantment enters, you gain 3 life for each time it was kicked.
//! Whenever one or more creatures you control deal combat damage to a player, you may reveal the
//! top card of your library and put it into your hand. If you do, you lose life equal to its mana
//! value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    Players::EachPlayer,
);

const LIFE_FOR_KICKER: Amount = Amount::If {
    condition: &Condition::Paid(CastingKind::Kicker),
    then: &Amount::Fixed(3),
    otherwise: &Amount::Fixed(0),
};
const LIFE_FOR_SECOND_KICKER: Amount = Amount::If {
    condition: &Condition::Paid(CastingKind::SecondKicker),
    then: &Amount::Fixed(3),
    otherwise: &Amount::Fixed(0),
};

pub static CARD: CardDef = Printed::StrongholdArena
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Sum(&LIFE_FOR_KICKER, &LIFE_FOR_SECOND_KICKER),
        }),
        Ability::triggered(&TRIGGER_0)
            .recipient_first()
            .effect(&sequence(&[
                may(
                    you(),
                    &sequence(&[reveal(top_of_library(&you(), 1)), return_to_hand(those())]),
                ),
                if_then(
                    Condition::Did,
                    &Effect::LoseLife {
                        player: you(),
                        amount: Amount::ManaValue(those()),
                    },
                ),
            ])),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{G}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{W}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();
