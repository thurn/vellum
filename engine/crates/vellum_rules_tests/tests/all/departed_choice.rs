//! An ability that reads what its source chose as it entered still reads it once that source has
//! left the battlefield ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the
//! object's last known information." The source leaves in response to the ability, or by the
//! ability's own instruction.
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::prelude::*;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::format::Format;

use super::cast::{cast, index_of};
use super::chosen::{decide, to_hand};
use super::{LAND, begin};
use crate::Other as _;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::Zone as In;
use crate::facade::{
    CardTable, DecisionKind, Decklist, GameTable, Opt, Profile, Replay, Scratch, State, apply,
};

const GAIN_CHOSEN_NUMBER: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::ChosenNumber,
};
const GAIN_FOR_CHOSEN_COLOR: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::Count(&permanents(Filter::Chosen(ChosenKind::Color))),
};
const PING_CHOSEN_PLAYER: Effect = Effect::DealDamage {
    to: Recipients::Players(Players::Chosen),
    amount: Amount::Fixed(1),
};

const fn artifact(abilities: &'static [Ability]) -> Face {
    let mut face = Face::EMPTY.types(Types::ARTIFACT).abilities(abilities);
    face.has_mana_cost = true;
    face
}

/// "As this artifact enters, choose [a value]. {0}: [Read it]. {0}: Sacrifice this artifact. [Read
/// it]."
macro_rules! chooser {
    ($name:literal, $kind:expr, $reads:expr) => {
        card(
            $name,
            &[artifact(&[
                Ability::replacing(&Replacement::choose_as_enters($kind)),
                Ability::activated(Cost::NONE).effect(&$reads),
                Ability::activated(Cost::NONE).effect(&sequence(&[sacrifice(this()), $reads])),
            ])],
        )
    };
}

static NUMBER: CardDef = chooser!(
    "Test Number",
    ChosenKind::Number { min: 1, max: 5 },
    GAIN_CHOSEN_NUMBER
);
static COLOR: CardDef = chooser!("Test Color", ChosenKind::Color, GAIN_FOR_CHOSEN_COLOR);
static PLAYER: CardDef = chooser!("Test Player", ChosenKind::Player, PING_CHOSEN_PLAYER);
static OGRE: CardDef = card(
    "Test Ogre",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .colors(Colors::RED)
        .power_toughness(3, 3)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &NUMBER, &COLOR, &PLAYER, &OGRE]);
const DECK: &Decklist = &[
    (28, LAND.name),
    (4, NUMBER.name),
    (4, COLOR.name),
    (4, PLAYER.name),
    (4, OGRE.name),
];

/// When the source leaves the battlefield.
#[derive(Clone, Copy, Debug)]
enum Leaves {
    Never,
    InResponse,
    ByItsOwnInstruction,
}

/// The change in each player's life, the active player's first, once `name`, for which its
/// controller chose `value`, has its ability resolve. Two red creatures are on the battlefield.
fn life_changes(name: &str, value: impl Fn(&State) -> Opt, leaves: Leaves) -> (i32, i32) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 7, Profile::EXACT).unwrap();
    begin(&t, &mut s);
    let mut x = Scratch::new();
    let me = s.turn().active();
    for player in [me, me.other()] {
        super::events::put(&t, &mut s, &mut x, player, OGRE.name);
    }
    let slot = to_hand(&t, &mut s, me, name);
    let ability = usize::from(matches!(leaves, Leaves::ByItsOwnInstruction));

    let d = decide(&t, &mut s, &mut x, &mut Replay);
    let casts = index_of(&d, cast(slot)).expect("castable");
    apply(&mut s, &t, &mut x, &mut Replay, casts);
    let d = until_asked(&t, &mut s, &mut x);
    let pick = index_of(&d, value(&s)).expect("a candidate for the value");
    apply(&mut s, &t, &mut x, &mut Replay, pick);

    let d = decide(&t, &mut s, &mut x, &mut Replay);
    let activates = (0..d.len())
        .map(crate::facade::Choice::at)
        .filter(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot: on, .. }) if on == slot)
        })
        .nth(ability)
        .expect("the ability is offered");
    apply(&mut s, &t, &mut x, &mut Replay, activates);
    assert_eq!(s.stack().len(), 1);
    if matches!(leaves, Leaves::InResponse) {
        event::move_one(
            &mut s,
            &t,
            &mut x.events,
            slot,
            In::Graveyard,
            Reason::Effect,
        )
        .unwrap();
    }
    until_asked(&t, &mut s, &mut x);
    let stays = matches!(leaves, Leaves::Never);
    assert_eq!(s.object(slot).zone() == In::Battlefield, stays);
    assert!(s.stack().is_empty());
    assert!(s.last_known_rows().is_empty(), "nothing reads it any more");
    let change = |player| i32::from(s.player(player).life()) - 20;
    (change(me), change(me.other()))
}

/// Passes priority until another decision comes or the stack is empty.
fn until_asked(t: &GameTable, s: &mut State, x: &mut Scratch) -> crate::facade::Decision {
    loop {
        let d = decide(t, s, x, &mut Replay);
        if d.kind != DecisionKind::Priority || s.stack().is_empty() {
            return d;
        }
        apply(s, t, x, &mut Replay, index_of(&d, Opt::Pass).unwrap());
    }
}

const EACH: [Leaves; 3] = [
    Leaves::Never,
    Leaves::InResponse,
    Leaves::ByItsOwnInstruction,
];

#[test]
fn a_departed_source_still_says_its_chosen_number() {
    for leaves in EACH {
        let four = |_: &State| Opt::Number(4);
        assert_eq!(
            life_changes(NUMBER.name, four, leaves),
            (4, 0),
            "{leaves:?}"
        );
    }
}

#[test]
fn a_departed_source_still_says_its_chosen_color() {
    for leaves in EACH {
        let color = |colors| {
            let number = ChosenValue::<crate::facade::Small>::Color(colors).number();
            move |_: &State| Opt::numbered(number)
        };
        let gained = |colors| life_changes(COLOR.name, color(colors), leaves);
        assert_eq!(gained(Colors::RED), (2, 0), "{leaves:?}");
        assert_eq!(gained(Colors::BLUE), (0, 0), "{leaves:?}");
    }
}

#[test]
fn a_departed_source_still_says_its_chosen_player() {
    for leaves in EACH {
        let opponent = |s: &State| Opt::Player(s.turn().active().other());
        assert_eq!(
            life_changes(PLAYER.name, opponent, leaves),
            (0, -1),
            "{leaves:?}"
        );
    }
}
