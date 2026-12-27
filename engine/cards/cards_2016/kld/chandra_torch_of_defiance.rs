// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Torch of Defiance {2}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! +1: Exile the top card of your library. You may cast that card. If you don't, Chandra deals 2
//! damage to each opponent.
//! +1: Add {R}{R}.
//! −3: Chandra deals 4 damage to target creature.
//! −7: You get an emblem with "Whenever you cast a spell, this emblem deals 5 damage to any
//! target."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILE_AND_CAST: Effect = sequence(&[
    exile(top_of_library(&Players::You, 1)),
    may_cast_on(you(), those(), &CastTerms::PLAIN),
    if_then(
        Condition::Not(&Condition::Did),
        &Effect::DealDamage {
            to: Recipients::Players(Players::EachOpponent),
            amount: Amount::Fixed(2),
        },
    ),
]);

pub static EMBLEM: CardDef = card(
    "Chandra, Torch of Defiance Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(5)),
    ])],
);

pub static CARD: CardDef = Printed::ChandraTorchOfDefiance
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&EXILE_AND_CAST),
        // A loyalty ability is never a mana ability, so it uses the stack [CR 605.1a].
        Ability::activated(Cost::loyalty(1)).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(2),
        )),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);
