// Generated from the card store by `just card header`: notes go below the end marker.
//! Curious Homunculus {1}{U}
//! Creature — Homunculus, 1/1
//!
//! {T}: Add {C}. Spend this mana only to cast an instant or sorcery spell.
//! At the beginning of your upkeep, if there are three or more instant and/or sorcery cards in your
//! graveyard, transform this creature.
//!
//! Voracious Reader
//! Creature — Eldrazi Homunculus, 3/4
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Instant and sorcery spells you cast cost {1} less to cast.
// End of the generated card header.
// Provisional (unread 848deec825e6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPENT_ONLY_0: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::CuriousHomunculus,
    PrintedShape::CuriousHomunculus,
    &[
        Printed::CuriousHomunculus.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)).spent_only(&SPENT_ONLY_0),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ))
                .effect(&transform(this())),
        ]),
        Printed::VoraciousReader.abilities(&[
            Ability::prowess(),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                SpellCost::Less(1),
            )),
        ]),
    ],
);
