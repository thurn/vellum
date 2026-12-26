//! What an ability asks of what has already happened: Garna, Bloodfist of Keld's "if it was
//! attacking", of a creature that has died, and Deadly Brew's "if you sacrificed a permanent
//! this way".

use super::{one_face, render};
use crate::prelude::*;
use crate::{Subject, TriggerEvent};

/// "Whenever another creature you control dies, draw a card if it was attacking. Otherwise,
/// Garna deals 1 damage to each opponent."
#[test]
fn a_creature_that_died_was_attacking() {
    static GARNA: CardDef = one_face(
        "Test Garna",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(4, 3)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                Subject::Another(Filter::All(&[creature(), yours()])),
            ))
            .effect(&if_else(
                Condition::Is(Objects::TriggeredOn, Filter::Attacking),
                &draw(you(), 1),
                &Effect::DealDamage {
                    to: Recipients::Players(Players::EachOpponent),
                    amount: Amount::Fixed(1),
                },
            ))])],
    );
    let text = render(&GARNA);
    assert!(text.contains("draw a card if it was attacking."), "{text}");
}

/// "Each player sacrifices a creature of their choice. If you sacrificed a permanent this way,
/// draw a card."
#[test]
fn a_permanent_you_sacrificed() {
    static BREW: CardDef = one_face(
        "Test Brew",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                sacrifice_chosen(each_player(), creature(), 1),
                if_then(
                    Condition::Compare(
                        Amount::ThoseOf(Players::You),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &draw(you(), 1),
                ),
            ]))])],
    );
    let text = render(&BREW);
    assert!(
        text.contains("you sacrificed a permanent this way"),
        "{text}"
    );
}

/// "Any opponent may tap an untapped creature they control. If they do, draw a card."
#[test]
fn any_opponent_may_tap_a_creature() {
    use crate::cost::{Chosen, CostAction, CostPart, Measure};
    static DARE: CardDef = one_face(
        "Test Dare",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                for_each_player(
                    Players::EachOpponent,
                    &may_pay_cost(
                        that_player(),
                        Cost::of_parts(&[CostPart::Chosen(
                            CostAction::Tap,
                            Chosen {
                                zone: Zone::Battlefield,
                                filter: creature(),
                                other: false,
                                measure: Measure::Count(1),
                            },
                        )]),
                    ),
                ),
                if_then(Condition::Did, &draw(you(), 1)),
            ]))])],
    );
    let text = render(&DARE);
    assert!(
        text.contains(
            "Any opponent may tap an untapped creature they control. If they do, draw a card."
        ),
        "{text}"
    );
}

/// "Any opponent may sacrifice a creature of their choice. If no one does, draw a card."
#[test]
fn no_opponent_sacrifices() {
    const SOMEONE_DID: Condition = Condition::Compare(
        Amount::ThoseOf(Players::EachOpponent),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    static TOLL: CardDef = one_face(
        "Test Toll",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                for_each_player(
                    Players::EachOpponent,
                    &may(
                        that_player(),
                        &sacrifice_chosen(that_player(), creature(), 1),
                    ),
                ),
                if_then(Condition::Not(&SOMEONE_DID), &draw(you(), 1)),
            ]))])],
    );
    let text = render(&TOLL);
    assert!(
        text.contains(
            "Any opponent may sacrifice a creature of their choice. If no one does, draw a card."
        ),
        "{text}"
    );
}

/// Patient Rebuilding: after another player's mill, the graveyard it filled is "their".
#[test]
fn a_milled_land_counts_from_the_millers_graveyard() {
    const fn counted(miller: Players) -> [Effect; 2] {
        [
            mill(miller, 3),
            Effect::Draw {
                player: Players::You,
                count: Amount::Count(&Objects::Matching(
                    &Objects::Those,
                    Filter::All(&[Filter::Types(Types::LAND), Filter::InZone(Zone::Graveyard)]),
                )),
            },
        ]
    }
    static YOURS: [Effect; 2] = counted(Players::You);
    static THEIRS: [Effect; 2] = counted(crate::effect::build::target_player());
    static MINE: CardDef = one_face(
        "Test Yours",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&YOURS))])],
    );
    static OTHER: CardDef = one_face(
        "Test Theirs",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&sequence(&THEIRS))])],
    );
    let yours = render(&MINE);
    assert!(
        yours.contains("put into your graveyard this way"),
        "{yours}"
    );
    let theirs = render(&OTHER);
    assert!(
        theirs.contains("for each land card put into their graveyard this way"),
        "{theirs}"
    );
}

/// Dryad Greenseeker looks at one card. A look at two says where the cards are taken from.
#[test]
fn only_a_single_card_is_taken_if_it_is_a_land() {
    const LAND: Choose = Choose {
        count: 1,
        up_to: true,
        filter: Filter::Types(Types::LAND),
        to: PutTo::Hand { reveal: true },
        different: None,
    };
    static ONE: Effect = dig_choose(you(), 1, &LAND, LibraryRest::Top);
    static TWO: Effect = dig_choose(you(), 2, &LAND, LibraryRest::Top);
    static SEEKER: CardDef = one_face(
        "Test One",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&ONE)])],
    );
    static WIDER: CardDef = one_face(
        "Test Two",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&TWO)])],
    );
    let one = render(&SEEKER);
    assert!(
        one.contains("If it's a land card, you may reveal it"),
        "{one}"
    );
    let two = render(&WIDER);
    assert!(!two.contains("If it's"), "{two}");
}

/// Chaos Wand: only a card that was offered as a cast leaves others that "weren't cast".
#[test]
fn only_a_cast_offer_leaves_cards_that_were_not_cast() {
    const fn found(when_found: &'static Effect) -> [Effect; 2] {
        [
            Effect::ExileUntil {
                player: crate::effect::build::target_player(),
                matching: ExileMatch::Card {
                    filter: Filter::Types(Types::SORCERY),
                    below: None,
                },
                when_found,
            },
            put_into_library(those(), LibraryPosition::BottomRandom),
        ]
    }
    static CAST: Effect = may_cast_free(you(), those());
    static LOSE: Effect = lose_life(you(), 1);
    static OFFERED: [Effect; 2] = found(&CAST);
    static NOT_OFFERED: [Effect; 2] = found(&LOSE);
    static WAND: CardDef = one_face(
        "Test Wand",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&sequence(&OFFERED))])],
    );
    static OTHER: CardDef = one_face(
        "Test No Cast",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell()
                .target(&TargetSpec::opponent())
                .effect(&sequence(&NOT_OFFERED))])],
    );
    let offered = render(&WAND);
    assert!(offered.contains("that weren't cast this way"), "{offered}");
    let not_offered = render(&OTHER);
    assert!(!not_offered.contains("weren't cast"), "{not_offered}");
}

/// Scapeshift's sacrifice has no "may". A search for a fixed number doesn't count it.
#[test]
fn a_search_for_that_many_leaves_the_sacrifice_without_a_may() {
    const fn then(search: Effect) -> [Effect; 3] {
        [
            choose_any_number(
                Players::You,
                cards_in(Zone::Battlefield, &Players::You, Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
            search,
        ]
    }
    const fn search(count: Amount) -> Effect {
        Effect::Search {
            player: Players::You,
            filter: Filter::Types(Types::LAND),
            count,
            found: Found::OntoBattlefieldTapped,
        }
    }
    static THAT_MANY: Effect = search(Amount::ThatMany);
    static SHUFFLE: Effect = shuffle(you());
    static COUNTED: [Effect; 3] = then(if_else(Condition::Did, &THAT_MANY, &SHUFFLE));
    static ONE: [Effect; 3] = then(search(Amount::Fixed(1)));
    static SHIFT: CardDef = one_face(
        "Test Shift",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&COUNTED))])],
    );
    static OTHER: CardDef = one_face(
        "Test Fixed",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&ONE))])],
    );
    let counted = render(&SHIFT);
    assert!(!counted.contains("may"), "{counted}");
    assert!(counted.contains("up to that many"), "{counted}");
    let fixed = render(&OTHER);
    assert!(fixed.contains("You may sacrifice"), "{fixed}");
}

/// Ursine Champion replaces its creature types with two. Two added types keep the old ones.
#[test]
fn replaced_creature_types_after_a_bonus_are_said_together() {
    const BEAR: Modification = Modification::SetSubtype(Subtype::Bear);
    const ALSO_BEAR: Modification = Modification::AddSubtype(Subtype::Bear);
    const BERSERKER: Modification = Modification::AddSubtype(Subtype::Berserker);
    const fn champion(types: &'static [Modification]) -> Effect {
        modify(this(), types, Duration::EndOfTurn)
    }
    static REPLACED: Effect = champion(&[Modification::ModifyPt(3, 3), BEAR, BERSERKER]);
    static ADDED: Effect = champion(&[Modification::ModifyPt(3, 3), ALSO_BEAR, BERSERKER]);
    static SET: CardDef = one_face(
        "Test Set",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::spell().effect(&REPLACED)])],
    );
    static ADD: CardDef = one_face(
        "Test Add",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::spell().effect(&ADDED)])],
    );
    let set = render(&SET);
    assert!(set.contains("becomes a Bear Berserker"), "{set}");
    assert!(!set.contains("in addition to"), "{set}");
    let add = render(&ADD);
    assert!(!add.contains("becomes a Bear Berserker until"), "{add}");
}
