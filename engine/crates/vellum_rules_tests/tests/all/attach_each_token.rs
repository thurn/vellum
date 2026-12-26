//! "Create X tokens. For each of those tokens, you may attach an Equipment you control to it."
//! No Equipment becomes attached to two of the tokens, in the layout that keeps equal tokens as
//! one stack too.

use vellum_card::prelude::*;

use super::LAND;
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::card::Prompt;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Replay, Scratch, Step};
use crate::facade::{apply, next};

const YOURS_NOT_ON_THOSE: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::AttachedTo(&Objects::Those)),
]));

/// A vanilla 2/1 token.
static DWARF: CardDef = card(
    "Test Dwarf",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// "{0}: Create three 2/1 tokens. For each of those tokens, you may attach an Equipment you
/// control to it."
static FORGE: CardDef = card(
    "Test Forge",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::mana(mana("{0}"))).effect(&sequence(&[
                create_tokens(you(), &DWARF, 3),
                for_each_object(
                    those(),
                    &sequence(&[
                        may_choose(
                            you(),
                            YOURS_NOT_ON_THOSE,
                            Prompt::new(Purpose::AttachWhich).most(1),
                        ),
                        attach(those(), Objects::Each),
                    ]),
                ),
            ])),
        ])],
)
.creating(&[&DWARF]);

/// An Equipment that does nothing.
static HELM: CardDef = card(
    "Test Helm",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Equipment]))],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &FORGE, &HELM]);
/// "Yes" to "you may".
const YES: Choice = Choice(0);
const DECK: &Decklist = &[(52, "Test Land"), (4, "Test Forge"), (4, "Test Helm")];

#[test]
fn an_equipment_attached_to_one_token_of_a_stack_is_not_offered_for_the_next() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &FORGE, 1);
    let helms = [(); 2].map(|()| put_token_stack_on_battlefield(&t, &mut s, me, &HELM, 1));
    let d = refresh_and_decide(&t, &mut s);
    let activate = (0..d.len())
        .position(|i| {
            matches!(
                d.candidates.option(Choice::at(i)),
                Some(Opt::Activate { .. })
            )
        })
        .expect("the artifact's ability");
    let mut x = Scratch::new();
    apply(&mut s, &t, &mut x, &mut Replay, Choice::at(activate));
    let mut offered = 0;
    loop {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("unexpected game over");
        };
        if d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        if d.kind == DecisionKind::YesNo {
            offered += 1;
            apply(&mut s, &t, &mut x, &mut Replay, YES);
            continue;
        }
        // Which Equipment, or a pass.
        let answer = (0..d.len())
            .position(|i| {
                matches!(
                    d.candidates.option(Choice::at(i)),
                    Some(Opt::Object(_) | Opt::Pass)
                )
            })
            .unwrap_or_else(|| panic!("no answer in {d:?}"));
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(answer));
    }
    assert_eq!(offered, 2, "nothing is left to offer the third token");
    let hosts = helms.map(|helm| s.object(helm).attached_to());
    assert!(hosts.iter().all(Option::is_some));
    assert_ne!(hosts[0], hosts[1]);
}
