//! Where a card's zone and owner are said.

use crate::effect::build::{
    cards_in, choose_cards_among, exile, exists, if_then, permanents, return_to_battlefield,
    return_to_hand, sequence, skip_next_untap, target, this,
};
use crate::ids::Zone;
use crate::prelude::{
    Ability, Condition, Effect, Filter, Players, TargetKind, TargetSpec, discard, hand_of,
    mana_value_is, nth_target, target_player, that_card, those, win_game, you,
};
use crate::render::render_ability;
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{LibraryPosition, Objects, Types};

const INSTANT: Filter = Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]);
const SORCERY: Filter = Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]);

#[test]
fn the_graveyard_follows_the_mana_value() {
    static BACK: Effect = return_to_battlefield(target());
    static ONE: TargetSpec = TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            mana_value_is(1),
        ]),
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&ONE).effect(&BACK)),
        "Return target creature card with mana value 1 from your graveyard to the battlefield."
    );
}

#[test]
fn alternatives_that_are_all_yours_return_to_your_hand() {
    static BACK: Effect = return_to_hand(target());
    static EITHER: TargetSpec = TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::AnyOf(&[INSTANT, SORCERY]),
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&EITHER).effect(&BACK)),
        "Return target instant or sorcery card from your graveyard to your hand."
    );
}

#[test]
fn two_targets_name_your_graveyard_once() {
    static BOTH: Effect = sequence(&[
        return_to_hand(Objects::And(&target(), &nth_target(1))),
        discard(you(), 1),
        exile(this()),
    ]);
    static TARGETS: [TargetSpec; 2] = [
        TargetSpec::up_to_one(TargetKind::GraveyardCard, INSTANT),
        TargetSpec::up_to_one(TargetKind::GraveyardCard, SORCERY),
    ];
    let said = render_ability(&Ability::spell().targeting(&TARGETS).effect(&BOTH));
    assert!(
        said.starts_with(
            "Return up to one target instant card and up to one target sorcery card from your \
             graveyard to your hand, then discard a card."
        ),
        "{said}"
    );
}

#[test]
fn cards_an_opponent_owns_are_in_their_graveyard() {
    static EXILE: Effect = exile(target());
    static TWO: TargetSpec = TargetSpec::exactly(
        2,
        TargetKind::GraveyardCard,
        Filter::Owned(&Players::EachOpponent),
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&TWO).effect(&EXILE)),
        "Exile two target cards from an opponent's graveyard."
    );
}

#[test]
fn a_card_put_into_your_graveyard_goes_to_your_library() {
    static DIES: Trigger = Trigger::of(
        TriggerEvent::PutIntoGraveyard {
            from: Some(Zone::Battlefield),
        },
        Subject::A(Filter::Types(Types::CREATURE)),
    )
    .whose(Players::You);
    static TOP: Effect = Effect::PutIntoLibrary {
        objects: that_card(),
        position: LibraryPosition::Top,
    };
    let said = render_ability(&Ability::triggered(&DIES).effect(&TOP));
    assert!(
        said.ends_with("put that card on top of your library."),
        "{said}"
    );
}

#[test]
fn a_permanents_own_ability_stops_your_next_untap() {
    static SKIP: Effect = skip_next_untap(this());
    assert_eq!(
        render_ability(&Ability::spell().effect(&SKIP)),
        "This spell doesn't untap during your next untap step."
    );
}

#[test]
fn returning_cards_as_creatures_names_the_targets_only_once() {
    use crate::effect::build::{if_else, onto_battlefield, put_onto_battlefield};
    use crate::{Amount, Comparison, Condition, Modification, PutOnto};

    static BACK: Effect = if_else(
        Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(3)),
        &put_onto_battlefield(&PutOnto {
            changed: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
            ],
            ..onto_battlefield(target())
        }),
        &return_to_battlefield(target()),
    );
    static CARDS: TargetSpec = TargetSpec::up_to_x(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    );
    assert_eq!(
        render_ability(&Ability::spell().target(&CARDS).effect(&BACK)),
        "Return up to X target artifact cards from your graveyard to the battlefield. \
         If X is 3 or more, those permanents are 2/3 creatures in addition to their other types."
    );
}

/// The hand of a creature "you own" is yours, and of one you control may be someone else's.
#[test]
fn a_dead_creature_you_own_returns_to_your_hand() {
    static BACK: Effect = return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard));
    static OWNED: Trigger = crate::prelude::another_owned_creature_dies();
    static CONTROLLED: Trigger = Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(crate::prelude::creature_you_control()),
    );
    assert_eq!(
        render_ability(&Ability::triggered(&OWNED).effect(&BACK)),
        "Whenever another creature you own dies, return it to your hand."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&CONTROLLED).effect(&BACK)),
        "Whenever another creature you control dies, return it to its owner's hand."
    );
}

#[test]
fn a_card_owned_in_each_of_several_zones_is_named_once() {
    const NAMED: Filter = Filter::Named("Test Hedron");
    const EXILED: Objects = Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[NAMED, Filter::Owned(&Players::You)]),
    };
    const IN_PLAY: Objects = permanents(Filter::All(&[
        NAMED,
        Filter::Owned(&Players::You),
        Filter::Not(&Filter::Token),
    ]));
    static WIN: Effect = if_then(
        Condition::All(&[
            exists(&EXILED),
            exists(&cards_in(Zone::Hand, &Players::You, NAMED)),
            exists(&cards_in(Zone::Graveyard, &Players::You, NAMED)),
            exists(&IN_PLAY),
        ]),
        &win_game(you()),
    );
    let said = render_ability(&Ability::spell().effect(&WIN));
    assert!(
        said.contains(
            "you own a card named Test Hedron in exile, in your hand, in your graveyard, and on the \
             battlefield"
        ),
        "{said}"
    );
}

#[test]
fn cards_a_player_chooses_from_their_hand_to_exile_are_one_instruction() {
    static EXILED: Effect = sequence(&[
        choose_cards_among(target_player(), hand_of(&target_player()), 2),
        exile(those()),
    ]);
    static OPPONENT: TargetSpec = TargetSpec::opponent();
    assert_eq!(
        render_ability(&Ability::spell().target(&OPPONENT).effect(&EXILED)),
        "Target opponent exiles two cards from their hand."
    );
}
