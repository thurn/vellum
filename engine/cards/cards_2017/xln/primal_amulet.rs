// Generated from the card store by `just card header`: notes go below the end marker.
//! Primal Amulet {4}
//! Artifact
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! Whenever you cast an instant or sorcery spell, put a charge counter on this artifact. Then if
//! there are four or more charge counters on it, you may remove those counters and transform it.
//!
//! Primal Wellspring
//! Land
//!
//! (Transforms from Primal Amulet.)
//! {T}: Add one mana of any color. When that mana is spent to cast an instant or sorcery spell,
//! copy that spell and you may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_CHARGES: Condition = Condition::Compare(
    Amount::Counters(this(), CounterKind::Charge),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

static COPIES_INSTANT_OR_SORCERY: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: instant_or_sorcery(),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = card_with_shape(
    Card::PrimalAmulet,
    PrintedShape::PrimalAmulet,
    &[
        Printed::PrimalAmulet.abilities(&[
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                instant_or_sorcery(),
                SpellCost::Less(1),
            )),
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &sequence(&[
                    add_counters(this(), CounterKind::Charge, 1),
                    if_then(
                        FOUR_CHARGES,
                        &may(
                            you(),
                            &sequence(&[
                                Effect::Counters(CounterEffect::RemoveCounters {
                                    objects: this(),
                                    kind: Some(CounterKind::Charge),
                                    count: Amount::Counters(this(), CounterKind::Charge),
                                    up_to: false,
                                }),
                                transform(this()),
                            ]),
                        ),
                    ),
                ]),
            ),
        ]),
        Printed::PrimalWellspring.abilities(&[
            Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&COPIES_INSTANT_OR_SORCERY),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&copy_spell(Objects::TriggeredOn)),
        ]),
    ],
);
