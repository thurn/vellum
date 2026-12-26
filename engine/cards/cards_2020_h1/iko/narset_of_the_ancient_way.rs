// Generated from the card store by `just card header`: notes go below the end marker.
//! Narset of the Ancient Way {1}{U}{R}{W}
//! Legendary Planeswalker — Narset, loyalty 4
//!
//! +1: You gain 2 life. Add {U}, {R}, or {W}. Spend this mana only to cast a noncreature spell.
//! −2: Draw a card, then you may discard a card. When you discard a nonland card this way, Narset
//! deals damage equal to that card's mana value to target creature or planeswalker.
//! −6: You get an emblem with "Whenever you cast a noncreature spell, this emblem deals 2 damage to
//! any target."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NONCREATURE_SPELL: ManaRestriction = ManaRestriction {
    cast: noncreature(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

/// The nonland card discarded, if it was one.
const NONLAND_DISCARDED: Objects =
    Objects::Matching(&Objects::Those, Filter::Not(&Filter::Types(Types::LAND)));

pub static EMBLEM: CardDef = card(
    "Narset of the Ancient Way Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])],
);

pub static CARD: CardDef = Printed::NarsetOfTheAncientWay
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            gain_life(you(), 2),
            add_restricted_mana_of_one_of(
                you(),
                Colors::BLUE.union(Colors::RED).union(Colors::WHITE),
                Amount::Fixed(1),
                &NONCREATURE_SPELL,
            ),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            draw(you(), 1),
            may(
                you(),
                &sequence(&[
                    discard(you(), 1),
                    reflexive_carrying(
                        Condition::Compare(
                            Amount::Count(&NONLAND_DISCARDED),
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                        3,
                        &Amount::ManaValue(NONLAND_DISCARDED),
                    ),
                ]),
            ),
        ])),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            )))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
    ])
    .card()
    .creating(&[&EMBLEM]);
