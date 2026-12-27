//! Cards that have an Adventure, against Beluna Grandsquall, Hearth Elemental, Sentinel of Lost
//! Lore, Howling Galefang and Mosswood Dreadknight.

use super::{one_face, render};
use crate::prelude::*;

const YOU_OWN: Filter = Filter::Owned(&Players::You);

#[test]
fn a_permanent_spell_with_an_adventure_costs_less() {
    static GIANT: CardDef = one_face(
        "Test Giant",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(4, 4)
            .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::All(&[Filter::Types(Types::PERMANENT), Filter::HasAdventure]),
                SpellCost::Less(1),
            ))])],
    );
    assert_eq!(
        render(&GIANT),
        "Permanent spells you cast that have an Adventure cost {1} less to cast."
    );
}

#[test]
fn types_and_adventures_are_counted_together() {
    static COUNTED: Amount = Amount::Count(&cards_in(
        Zone::Graveyard,
        &you(),
        Filter::AnyOf(&[instant_or_sorcery(), Filter::HasAdventure]),
    ));
    static LESS: RuleChange = RuleChange::costs_less_for_each(&COUNTED);
    static ELEMENTAL: CardDef = one_face(
        "Test Elemental",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(4, 5)
            .abilities(&[Ability::rule_change(&LESS).on_the_stack()])],
    );
    assert_eq!(
        render(&ELEMENTAL),
        "This spell costs {X} less to cast, where X is the number of cards in your graveyard that \
         are instant cards, sorcery cards, and/or have an Adventure."
    );
}

#[test]
fn a_card_in_exile_that_has_an_adventure_is_counted_and_targeted() {
    static WATCHER: CardDef = one_face(
        "Test Watcher",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(1, 1)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: Some(Condition::Compare(
                        Amount::Count(&Objects::All {
                            zone: Zone::Exile,
                            filter: Filter::All(&[YOU_OWN, Filter::HasAdventure]),
                        }),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    )),
                    modifications: &[Modification::AddKeywords(Keywords::HASTE)],
                }),
                when_enters(&return_to_hand(target())).target(&TargetSpec::exiled_card(
                    Filter::All(&[YOU_OWN, Filter::HasAdventure]),
                )),
                when_enters(&put_into_library(target(), LibraryPosition::Bottom)).target(
                    &TargetSpec::exiled_card(Filter::All(&[
                        Filter::Not(&YOU_OWN),
                        Filter::HasAdventure,
                    ])),
                ),
            ])],
    );
    assert_eq!(
        render(&WATCHER),
        "As long as you own a card in exile that has an Adventure, this creature has haste.\n\
         When this creature enters, return target card you own in exile that has an Adventure to \
         your hand.\n\
         When this creature enters, put target card you don't own in exile that has an Adventure \
         on the bottom of its owner's library."
    );
}

#[test]
fn a_dead_creature_is_cast_as_an_adventure() {
    static KNIGHT: CardDef = one_face(
        "Test Knight",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(3, 2)
            .abilities(&[Ability::triggered(&Trigger::DIES).effect(&permit_cast(
                you(),
                Objects::Matching(&Objects::TriggeredOnIn(Zone::Graveyard), YOU_OWN),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.as_an_adventure(),
            ))])],
    );
    assert_eq!(
        render(&KNIGHT),
        "When this creature dies, you may cast it from your graveyard as an Adventure until the \
         end of your next turn."
    );
}

#[test]
fn an_opponent_owns_a_card_in_exile() {
    static WARDEN: CardDef = one_face(
        "Test Warden",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(2, 2)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: this(),
                condition: Some(Condition::Compare(
                    Amount::Count(&Objects::All {
                        zone: Zone::Exile,
                        filter: Filter::Owned(&Players::EachOpponent),
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                )),
                modifications: &[Modification::ModifyPt(2, 2)],
            })])],
    );
    assert_eq!(
        render(&WARDEN),
        "As long as an opponent owns a card in exile, this creature gets +2/+2."
    );
}
