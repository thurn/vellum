//! The checks of a look at the top of a library, and of a permission that lasts until its source
//! exiles another card.

use super::*;
use crate::effect::Taken;
use crate::effect::build::{change_rule, dig, dig_looking, reveal_until_then};
use crate::{Amount, Choose, FaceDownWay, PutTo, Revealed, SpellCost};

/// A look at another player's library does nothing but exile cards face down, and one or more.
#[test]
fn a_look_at_another_library_only_exiles_face_down() {
    const fn look(take: Taken, rest: LibraryRest) -> Effect {
        Effect::Dig {
            player: you(),
            library: Some(&Players::EachOpponent),
            look: Amount::Fixed(3),
            take,
            top: 0,
            top_optional: false,
            rest,
        }
    }
    const RANDOM: LibraryRest = LibraryRest::Bottom(LibraryOrder::Random);
    const TWO: &[Ability] = &[Ability::spell().effect(&look(Taken::FaceDown(2), RANDOM))];
    const ANY: LibraryRest = LibraryRest::Bottom(LibraryOrder::Any);
    const ORDERED: &[Ability] = &[Ability::spell().effect(&look(Taken::FaceDown(1), ANY))];
    const OWN_ORDERED: &[Ability] = &[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: Some(&Players::You),
        look: Amount::Fixed(3),
        take: Taken::FaceDown(1),
        top: 0,
        top_optional: false,
        rest: ANY,
    })];
    const NONE: &[Ability] = &[Ability::spell().effect(&look(Taken::FaceDown(0), RANDOM))];
    const TO_HAND: &[Ability] = &[Ability::spell().effect(&look(taken_into_hand(1), RANDOM))];
    const ON_TOP: &[Ability] =
        &[Ability::spell().effect(&look(Taken::FaceDown(2), LibraryRest::Top))];
    assert_eq!(checked(TWO), Ok(()));
    assert_eq!(checked(OWN_ORDERED), Ok(()));
    for refused in [ORDERED, NONE, TO_HAND, ON_TOP] {
        assert_eq!(checked(refused), Err(Malformed::Dig));
    }
}

/// Only the cards chosen from a look are put onto the battlefield face down, not those a search
/// splits between two places.
#[test]
fn only_a_look_turns_cards_face_down() {
    const CLOAKED: PutTo = PutTo::BattlefieldFaceDown(FaceDownWay::Cloak);
    const LOOK: &[Ability] = &[Ability::spell().effect(&dig(
        you(),
        5,
        Taken::Choose(&Choose {
            count: 2,
            up_to: false,
            filter: Filter::Any,
            to: CLOAKED,
            different: None,
        }),
        LibraryOrder::Random,
    ))];
    const fn search(first: PutTo, rest: PutTo) -> Effect {
        Effect::Search {
            player: you(),
            filter: Filter::Any,
            count: Amount::Fixed(2),
            found: Found::Split { first, rest },
        }
    }
    const FIRST: &[Ability] = &[Ability::spell().effect(&search(CLOAKED, PutTo::Exile))];
    const REST: &[Ability] = &[Ability::spell().effect(&search(PutTo::Exile, CLOAKED))];
    assert_eq!(checked(LOOK), Ok(()));
    assert_eq!(checked(FIRST), Err(Malformed::Dig));
    assert_eq!(checked(REST), Err(Malformed::Dig));
}

/// A split that sends one card first is [`Found::Split`], and one that sends as many as the search
/// can find splits nothing.
#[test]
fn a_search_splits_off_two_or_more_of_the_cards_it_may_find() {
    const fn search(count: u8, most: u8) -> Effect {
        Effect::Search {
            player: you(),
            filter: Filter::Any,
            count: Amount::Fixed(most),
            found: Found::SplitMany {
                count,
                first: PutTo::Battlefield { tapped: true },
                rest: PutTo::Hand { reveal: false },
            },
        }
    }
    const TWO_OF_THREE: &[Ability] = &[Ability::spell().effect(&search(2, 3))];
    const ONE_OF_THREE: &[Ability] = &[Ability::spell().effect(&search(1, 3))];
    const ALL_THREE: &[Ability] = &[Ability::spell().effect(&search(3, 3))];
    assert_eq!(checked(TWO_OF_THREE), Ok(()));
    assert!(checked(ONE_OF_THREE).is_err() && checked(ALL_THREE).is_err());
}

/// "Until you exile another card with this creature" is a permission's duration alone.
#[test]
fn only_a_permission_lasts_until_another_card_is_exiled() {
    const RULE: &[Ability] = &[Ability::spell().effect(&change_rule(
        &RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(1)),
        Duration::UntilAnotherExiledWithThis,
    ))];
    assert_eq!(checked(RULE), Err(Malformed::UntilAnotherExiled));
}

/// "Put one of them into your hand, put one of them on the bottom of your library, and exile one of
/// them": only the second of two picks goes to the bottom, and only one card of it.
#[test]
fn the_second_pick_of_a_look_puts_one_card_on_the_bottom() {
    const fn bottom(count: u8) -> Choose {
        Choose {
            count,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::LibraryBottom,
            different: None,
        }
    }
    const fn look(take: Taken) -> Effect {
        dig_looking(you(), Amount::Fixed(3), take, LibraryRest::Exile)
    }
    const HAND: Choose = Choose::into_hand(1);
    const SECOND: &[Ability] =
        &[Ability::spell().effect(&look(Taken::ChooseThen(&HAND, &bottom(1))))];
    const TWO: &[Ability] = &[Ability::spell().effect(&look(Taken::ChooseThen(&HAND, &bottom(2))))];
    const FIRST: &[Ability] =
        &[Ability::spell().effect(&look(Taken::ChooseThen(&bottom(1), &HAND)))];
    const ONLY: &[Ability] = &[Ability::spell().effect(&look(Taken::Choose(&bottom(1))))];
    assert_eq!(checked(SECOND), Ok(()));
    for refused in [TWO, FIRST, ONLY] {
        assert_eq!(checked(refused), Err(Malformed::Dig));
    }
}

/// Exiled cards are shared only after a shuffle, and a revealed card that isn't cast goes to the
/// hand.
#[test]
fn shared_and_revealed_cards_go_only_where_their_words_say() {
    const RANDOM: LibraryRest = LibraryRest::Bottom(LibraryOrder::Random);
    const fn share(max: u8, rest: LibraryRest) -> Effect {
        let take = Taken::ExileThenShare {
            filter: &Filter::Types(Types::CREATURE),
            max,
            chooser: &Players::EachOpponent,
        };
        dig_looking(you(), Amount::Fixed(10), take, rest)
    }
    const fn reveal(rest: LibraryRest) -> Effect {
        let take = Taken::RevealMayCastBelowOrHand(&Amount::Fixed(3));
        dig_looking(you(), Amount::Fixed(1), take, rest)
    }
    const SHARED: &[Ability] = &[Ability::spell().effect(&share(2, LibraryRest::Shuffled))];
    const REVEALED: &[Ability] = &[Ability::spell().effect(&reveal(LibraryRest::Hand))];
    const NONE: &[Ability] = &[Ability::spell().effect(&share(0, LibraryRest::Shuffled))];
    const UNSHUFFLED: &[Ability] = &[Ability::spell().effect(&share(2, RANDOM))];
    const BOTTOMED: &[Ability] = &[Ability::spell().effect(&reveal(RANDOM))];
    assert_eq!(checked(SHARED), Ok(()));
    assert_eq!(checked(REVEALED), Ok(()));
    for refused in [NONE, UNSHUFFLED, BOTTOMED] {
        assert_eq!(checked(refused), Err(Malformed::Dig));
    }
}

/// Only the card that a reveal-until finds enters attacking: no way of taking cards from a look has
/// anyone choose what they attack.
#[test]
fn only_a_reveal_until_puts_a_card_onto_the_battlefield_attacking() {
    const fn take(to: PutTo) -> Choose {
        Choose {
            count: 1,
            up_to: false,
            filter: Filter::Any,
            to,
            different: None,
        }
    }
    const ATTACKING: Choose = take(PutTo::BattlefieldAttacking);
    const HAND: Choose = take(PutTo::Hand { reveal: false });
    const RANDOM: LibraryOrder = LibraryOrder::Random;
    const FOUND: &[Ability] = &[Ability::spell().effect(&reveal_until_then(
        you(),
        Filter::Any,
        &Revealed {
            found: PutTo::BattlefieldAttacking,
            rest: LibraryRest::Bottom(RANDOM),
            matches: 1,
        },
    ))];
    const CHOSEN: &[Ability] =
        &[Ability::spell().effect(&dig(you(), 5, Taken::Choose(&ATTACKING), RANDOM))];
    const REVEALED: &[Ability] =
        &[Ability::spell().effect(&dig(you(), 5, Taken::ChooseRevealed(&ATTACKING), RANDOM))];
    const SECOND: &[Ability] =
        &[Ability::spell().effect(&dig(you(), 5, Taken::ChooseThen(&HAND, &ATTACKING), RANDOM))];
    assert_eq!(checked(FOUND), Ok(()));
    assert_eq!(checked(CHOSEN), Ok(()));
    for refused in [REVEALED, SECOND] {
        assert_eq!(checked(refused), Err(Malformed::Dig));
    }
}
