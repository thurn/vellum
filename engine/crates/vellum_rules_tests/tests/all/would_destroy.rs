//! "Counter target spell if it would destroy a land you control", the ability of Equinox: whether
//! a spell on the stack would destroy something if it resolved as the ability does.
//!
//! Each case casts a spell, activates the ability for it and lets the ability resolve. The answer
//! is whether the spell is still on the stack.

use vellum_card::effect::build::{
    carried_object, choose, choose_at_random, counter, delay_with, destroy,
    destroy_without_regeneration, each_player, for_each_object, gain_life, if_then, may, modify,
    permanents, permanents_controlled_by, regenerate, sacrifice_chosen, scry, sequence, target,
    those, unless_any, you,
};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, Cost, CostPart, Duration, Effect, Face,
    Filter, Keywords, LayerSpec, ManaCost, Modal, Mode, Modification, Objects, Players, Prompt,
    Purpose, Recipients, Replacement, Subtype, Subtypes, TargetKind, TargetSpec, Trigger, Types,
};
use vellum_kernel::format::Format;

use super::cast::{Game, cast};
use super::shield_counters::settle;
use super::{LAND, fingerprint};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{CounterKind, TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    State, Step, apply, next,
};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const SORCERY: Face = FREE.types(Types::SORCERY);
const A_LAND: TargetSpec = TargetSpec::permanent(Filter::Types(Types::LAND));
const LANDS: Objects = permanents(Filter::Types(Types::LAND));
const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));
static YOUR_LANDS: Objects = permanents_controlled_by(&Players::You, Filter::Types(Types::LAND));

const WATCH: Ability = Ability::activated(Cost::TAP)
    .target(&TargetSpec::spell())
    .effect(&if_then(
        Condition::WouldDestroy {
            spell: target(),
            objects: permanents_controlled_by(&Players::You, Filter::Types(Types::LAND)),
        },
        &counter(target()),
    ));

/// "{T}: Counter target spell if it would destroy a land you control."
static SENTRY: CardDef = card(
    "Test Sentry",
    &[FREE.types(Types::ARTIFACT).abilities(&[WATCH])],
);
/// The same card with an ability that never does anything.
static IDLER: CardDef = card(
    "Test Sentry",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP)
            .target(&TargetSpec::spell())
            .effect(&if_then(
                Condition::Compare(
                    Amount::Count(&YOUR_LANDS),
                    Comparison::MoreThan,
                    Amount::Fixed(200),
                ),
                &counter(target()),
            ))])],
);
/// "Enchant land. Enchanted land has '{T}: Counter target spell if it would destroy a land you
/// control.'"
static AURA: CardDef = card(
    "Test Watching Aura",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&A_LAND),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
        ])
        .grants(&[WATCH])],
);

/// "Destroy target land."
static RAZE: CardDef = card(
    "Test Raze",
    &[SORCERY.abilities(&[Ability::spell().target(&A_LAND).effect(&destroy(target()))])],
);
/// "Destroy two target lands."
static RAZE_TWO: CardDef = card(
    "Test Raze Two",
    &[SORCERY.abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])],
);
/// "Destroy all lands."
static RUIN: CardDef = card(
    "Test Ruin",
    &[SORCERY.abilities(&[Ability::spell().effect(&destroy(LANDS))])],
);
/// "Destroy all creatures. They can't be regenerated."
static WRATH: CardDef = card(
    "Test Wrath",
    &[SORCERY.abilities(&[Ability::spell().effect(&destroy_without_regeneration(CREATURES))])],
);
/// "Destroy all creatures."
static JUDGMENT: CardDef = card(
    "Test Judgment",
    &[SORCERY.abilities(&[Ability::spell().effect(&destroy(CREATURES))])],
);
/// "All lands become 1/1 creatures until end of turn. Destroy all creatures."
static WAKE_AND_SLAY: CardDef = card(
    "Test Wake and Slay",
    &[SORCERY.abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            LANDS,
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
            Duration::EndOfTurn,
        ),
        destroy(CREATURES),
    ]))])],
);
/// "All lands gain indestructible until end of turn. Destroy all lands."
static GUARD_AND_RUIN: CardDef = card(
    "Test Guard and Ruin",
    &[SORCERY.abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            LANDS,
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        destroy(LANDS),
    ]))])],
);
/// "Scry 2, then destroy target land."
static FORESIGHT: CardDef = card(
    "Test Foresight",
    &[SORCERY.abilities(&[Ability::spell()
        .target(&A_LAND)
        .effect(&sequence(&[scry(you(), 2), destroy(target())]))])],
);
/// "Choose a land, then destroy it."
static PICK_AND_RAZE: CardDef = card(
    "Test Pick and Raze",
    &[SORCERY.abilities(&[Ability::spell().effect(&sequence(&[
        choose(you(), LANDS, Prompt::new(Purpose::Choose).most(1)),
        destroy(those()),
    ]))])],
);
/// "You may destroy target land."
static PERHAPS: CardDef = card(
    "Test Perhaps",
    &[SORCERY.abilities(&[Ability::spell()
        .target(&A_LAND)
        .effect(&may(you(), &destroy(target())))])],
);
/// "Choose one — • Destroy target land. • You gain 1 life."
static CHARM: CardDef = card(
    "Test Charm",
    &[SORCERY.abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&destroy(target()), &[A_LAND]),
        Mode::new(&gain_life(you(), 1), &[]),
    ]))])],
);
/// "For each land, destroy that land unless any player pays 1 life."
static CLEANSING: CardDef = card(
    "Test Cleansing",
    &[
        SORCERY.abilities(&[Ability::spell().effect(&for_each_object(
            LANDS,
            &unless_any(
                &destroy(Objects::Each),
                each_player(),
                Cost::part(&CostPart::Life(1)),
            ),
        ))]),
    ],
);
/// "This deals 3 damage to target creature."
static BOLT: CardDef = card(
    "Test Bolt",
    &[
        SORCERY.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        )]),
    ],
);
/// "Each player sacrifices a land."
static TREMOR: CardDef = card(
    "Test Tremor",
    &[
        SORCERY.abilities(&[Ability::spell().effect(&sacrifice_chosen(
            each_player(),
            Filter::Types(Types::LAND),
            1,
        ))]),
    ],
);
/// "Choose two target lands. Destroy one of them at random."
static WILD_RAZE: CardDef = card(
    "Test Wild Raze",
    &[SORCERY.abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[choose_at_random(target()), destroy(those())]))])],
);
/// "As an additional cost to cast this spell, sacrifice a land. / Destroy all creatures."
static TITHE: CardDef = card(
    "Test Tithe",
    &[SORCERY
        .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::LAND))])
        .abilities(&[Ability::spell().effect(&destroy(CREATURES))])],
);
/// "Choose target land. Destroy it at the beginning of the next end step."
static TIME_BOMB: CardDef = card(
    "Test Time Bomb",
    &[SORCERY.abilities(&[
        Ability::spell()
            .target(&A_LAND)
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])],
);
/// "{X}: If X is 2 or more, destroy all lands."
static SURGE: CardDef = card(
    "Test Surge",
    &[Face {
        cost: ManaCost::X,
        ..SORCERY.abilities(&[Ability::spell().effect(&if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(2)),
            &destroy(LANDS),
        ))])
    }],
);
/// "Reveal the top card of your library. If it's a land card, destroy all lands."
static GAMBLE: CardDef = card(
    "Test Gamble",
    &[SORCERY.abilities(&[Ability::spell().effect(&if_then(
        Condition::Is(
            Objects::LibraryTop {
                players: &Players::You,
                count: &Amount::Fixed(1),
            },
            Filter::Types(Types::LAND),
        ),
        &destroy(LANDS),
    ))])],
);
/// "When this enters, destroy all lands.."
static WRECKER: CardDef = card(
    "Test Wrecker",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..FREE.abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&destroy(LANDS))])
    }],
);
/// "Lands are 1/1 creatures in addition to their other types."
static ANIMATOR: CardDef = card(
    "Test Animator",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: LANDS,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        })])],
);
/// "Lands you control have indestructible."
static BULWARK: CardDef = card(
    "Test Bulwark",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        })])],
);
/// "Regenerate target creature."
static WARD: CardDef = card(
    "Test Ward",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&regenerate(target()))])],
);
/// An Aura with umbra armor.
static UMBRA: CardDef = card(
    "Test Umbra",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::umbra_armor(),
        ])],
);
/// A card that puts shield counters, so that the game's table reads them.
static SHIELDED: CardDef = card(
    "Test Shielded",
    &[FREE.types(Types::ARTIFACT).abilities(&[Ability::replacing(
        &Replacement::enters_with_counters(CounterKind::Shield, &Amount::Fixed(1)),
    )])],
);

macro_rules! table {
    ($sentry:ident) => {
        CardTable::new(&[
            &LAND,
            &$sentry,
            &AURA,
            &RAZE,
            &RAZE_TWO,
            &RUIN,
            &WRATH,
            &JUDGMENT,
            &WAKE_AND_SLAY,
            &GUARD_AND_RUIN,
            &FORESIGHT,
            &PICK_AND_RAZE,
            &PERHAPS,
            &CHARM,
            &CLEANSING,
            &BOLT,
            &TREMOR,
            &WILD_RAZE,
            &TITHE,
            &TIME_BOMB,
            &SURGE,
            &GAMBLE,
            &WRECKER,
            &ANIMATOR,
            &BULWARK,
            &WARD,
            &UMBRA,
            &SHIELDED,
        ])
    };
}
static CARDS: CardTable = table!(SENTRY);
static IDLE_CARDS: CardTable = table!(IDLER);
const DECK: &Decklist = &[
    (30, LAND.name),
    (1, SENTRY.name),
    (1, AURA.name),
    (2, RAZE.name),
    (1, RAZE_TWO.name),
    (1, RUIN.name),
    (1, WRATH.name),
    (1, JUDGMENT.name),
    (1, WAKE_AND_SLAY.name),
    (1, GUARD_AND_RUIN.name),
    (1, FORESIGHT.name),
    (1, PICK_AND_RAZE.name),
    (1, PERHAPS.name),
    (1, CHARM.name),
    (1, CLEANSING.name),
    (1, BOLT.name),
    (1, TREMOR.name),
    (1, WILD_RAZE.name),
    (1, TITHE.name),
    (1, TIME_BOMB.name),
    (1, SURGE.name),
    (1, GAMBLE.name),
    (1, WRECKER.name),
    (1, ANIMATOR.name),
    (1, BULWARK.name),
    (1, WARD.name),
    (1, UMBRA.name),
    (1, SHIELDED.name),
];

/// A game in which `me` has the Sentry, and what the tests name in it.
struct Watched {
    g: Game,
    sentry: Slot,
    /// Two lands of `me`'s.
    mine: [Slot; 2],
    /// Two lands of the opponent's.
    theirs: [Slot; 2],
}

fn watched() -> Watched {
    watched_with(&CARDS)
}

fn watched_with(cards: &'static CardTable) -> Watched {
    let mut g = Game::with(cards, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let sentry = g.give(me, SENTRY.name, Zone::Battlefield);
    let mine = [(); 2].map(|()| g.give(me, LAND.name, Zone::Battlefield));
    let theirs = [(); 2].map(|()| g.give(them, LAND.name, Zone::Battlefield));
    Watched {
        g,
        sentry,
        mine,
        theirs,
    }
}

impl Watched {
    /// The opponent casts the card of that name at `targets`, and passes priority.
    fn cast(&mut self, name: &str, targets: &[Slot]) -> Slot {
        self.cast_choosing(name, None, targets)
    }

    /// The same, choosing `number` as X or as the mode first.
    fn cast_choosing(&mut self, name: &str, number: Option<u8>, targets: &[Slot]) -> Slot {
        let g = &mut self.g;
        let spell = g.give(g.them, name, Zone::Hand);
        g.main(g.them);
        g.pick(cast(spell));
        if let Some(number) = number {
            g.pick(Opt::Number(number));
        }
        for &target in targets {
            // The last of the legal targets is chosen without asking.
            if g.current().kind != DecisionKind::Priority {
                g.pick_object(target);
            }
        }
        while g.current().kind != DecisionKind::Priority {
            // What pays for X.
            g.choose(Choice(0));
        }
        assert_eq!(g.s.object(spell).zone(), Zone::Stack);
        g.choose(Choice(0));
        spell
    }

    /// The Sentry's controller activates it for the one spell on the stack, and it resolves.
    /// Returns whether it countered the spell.
    fn counters(&mut self, spell: Slot) -> bool {
        self.g.pick(Opt::Activate {
            slot: self.sentry,
            ability: ObjectAbility::own(0),
        });
        self.g.pass_both();
        self.g.s.check_invariants(&self.g.t).unwrap();
        self.g.s.object(spell).zone() != Zone::Stack
    }

    /// Whether the Sentry counters the card of that name, cast at `targets`.
    fn stops(&mut self, name: &str, targets: &[Slot]) -> bool {
        let spell = self.cast(name, targets);
        self.counters(spell)
    }

    fn animate(&mut self) {
        self.g.give(self.g.them, ANIMATOR.name, Zone::Battlefield);
        settle(&mut self.g);
    }

    /// Takes a permanent off the battlefield.
    fn bounce(&mut self, slot: Slot) {
        (self.g.s)
            .move_object(&mut Sink::off(), slot, Zone::Hand, Place::Top)
            .unwrap();
        settle(&mut self.g);
    }
}

/// A ruling on Equinox: "The ability can target any spell, even one that would not destroy a
/// land."
#[test]
fn a_spell_that_destroys_target_land_is_countered_if_the_land_is_yours() {
    let mut w = watched();
    let mine = w.mine[0];
    assert!(w.stops(RAZE.name, &[mine]));
    assert_eq!(w.g.s.object(mine).zone(), Zone::Battlefield);

    let mut w = watched();
    let theirs = w.theirs[0];
    assert!(!w.stops(RAZE.name, &[theirs]));
    w.g.pass_both();
    assert_eq!(w.g.s.object(theirs).zone(), Zone::Graveyard);

    let mut w = watched();
    let spell = w.cast_choosing(CHARM.name, Some(1), &[]);
    assert!(!w.counters(spell));
}

#[test]
fn destroying_every_land_is_countered_unless_yours_are_indestructible() {
    assert!(watched().stops(RUIN.name, &[]));

    let mut w = watched();
    w.g.give(w.g.me, BULWARK.name, Zone::Battlefield);
    assert!(!w.stops(RUIN.name, &[]));

    // The opponent's lands are the indestructible ones.
    let mut w = watched();
    w.g.give(w.g.them, BULWARK.name, Zone::Battlefield);
    assert!(w.stops(RUIN.name, &[]));

    let mut w = watched();
    for land in w.mine {
        w.bounce(land);
    }
    assert!(!w.stops(RUIN.name, &[]), "you control no land");
}

/// A ruling on Equinox: "When the activated ability resolves, determine whether the targeted spell
/// would destroy a land if it resolved right then."
#[test]
fn only_targets_still_legal_as_the_ability_resolves_count() {
    let mut w = watched();
    let gone = w.mine[0];
    let spell = w.cast(RAZE.name, &[gone]);
    w.bounce(gone);
    assert!(!w.counters(spell), "the spell won't resolve");

    for (kept_is_mine, countered) in [(true, true), (false, false)] {
        let mut w = watched();
        let (mine, theirs) = (w.mine[0], w.theirs[0]);
        let spell = w.cast(RAZE_TWO.name, &[mine, theirs]);
        w.bounce(if kept_is_mine { theirs } else { mine });
        assert_eq!(w.counters(spell), countered);
    }
}

#[test]
fn a_regeneration_shield_saves_a_land_only_if_the_spell_allows_it() {
    for (name, countered) in [(WRATH.name, true), (JUDGMENT.name, false)] {
        let mut w = watched();
        w.bounce(w.mine[1]);
        w.animate();
        let (me, land) = (w.g.me, w.mine[0]);
        let ward = w.g.give(me, WARD.name, Zone::Hand);
        w.g.main(me);
        w.g.pick(cast(ward));
        w.g.pick_object(land);
        w.g.pass_both();
        assert_eq!(w.stops(name, &[]), countered, "{name}");
    }
    // With no shield, both are.
    for name in [WRATH.name, JUDGMENT.name] {
        let mut w = watched();
        w.animate();
        assert!(w.stops(name, &[]), "{name}");
    }
}

#[test]
fn a_shield_counter_or_umbra_armor_saves_a_land() {
    let mut w = watched();
    for land in w.mine {
        (w.g.s.board())
            .set_counters(land, CounterKind::Shield, 1)
            .unwrap();
    }
    assert!(!w.stops(RUIN.name, &[]));

    let mut w = watched();
    w.bounce(w.mine[1]);
    w.animate();
    let umbra = w.g.give(w.g.me, UMBRA.name, Zone::Battlefield);
    w.g.s.board().attach(umbra, w.mine[0]);
    settle(&mut w.g);
    assert!(!w.stops(WRATH.name, &[]));

    // One land saved is not all of them.
    let mut w = watched();
    (w.g.s.board())
        .set_counters(w.mine[0], CounterKind::Shield, 1)
        .unwrap();
    assert!(w.stops(RUIN.name, &[]));
}

#[test]
fn what_the_spell_does_first_counts() {
    assert!(!watched().stops(WRATH.name, &[]), "no land is a creature");
    assert!(watched().stops(WAKE_AND_SLAY.name, &[]));
    assert!(!watched().stops(GUARD_AND_RUIN.name, &[]));
}

/// A ruling on Equinox: "Will not counter a spell which would destroy a land only if a choice is
/// made."
#[test]
fn a_question_counts_only_if_the_destruction_reads_its_answer() {
    let mut w = watched();
    let mine = w.mine[0];
    assert!(w.stops(FORESIGHT.name, &[mine]));
    let mut w = watched();
    let theirs = w.theirs[0];
    assert!(!w.stops(FORESIGHT.name, &[theirs]));

    assert!(!watched().stops(PICK_AND_RAZE.name, &[]));
    let mut w = watched();
    let mine = w.mine[0];
    assert!(!w.stops(PERHAPS.name, &[mine]));
    assert!(!watched().stops(CLEANSING.name, &[]));
}

#[test]
fn a_modal_spell_answers_by_its_chosen_mode() {
    let mut w = watched();
    let mine = w.mine[0];
    let spell = w.cast_choosing(CHARM.name, Some(0), &[mine]);
    assert!(w.counters(spell));
    let mut w = watched();
    let spell = w.cast_choosing(CHARM.name, Some(1), &[]);
    assert!(!w.counters(spell));
}

#[test]
fn x_is_the_value_chosen_for_the_spell() {
    for (x, countered) in [(1, false), (2, true)] {
        let mut w = watched();
        let spell = w.cast_choosing(SURGE.name, Some(x), &[]);
        assert_eq!(w.counters(spell), countered, "X is {x}");
    }
}

/// Damage that would kill a land is not the spell destroying it (see CR 704.5g), and neither is a
/// sacrifice, a random choice or what a permanent does once it has entered.
#[test]
fn damage_sacrifice_chance_and_triggers_are_no_destruction() {
    let mut w = watched();
    w.animate();
    let mine = w.mine[0];
    assert!(!w.stops(BOLT.name, &[mine]));

    assert!(!watched().stops(TREMOR.name, &[]));

    let mut w = watched();
    let either = [w.mine[0], w.theirs[0]];
    assert!(!w.stops(WILD_RAZE.name, &either), "a chance is not enough");

    assert!(!watched().stops(WRECKER.name, &[]));

    let mut w = watched();
    let mine = w.mine[0];
    assert!(!w.stops(TIME_BOMB.name, &[mine]), "a later ability does it");
}

/// A ruling on Equinox: it does not counter a spell "that requires sacrificing land as part of the
/// cost to cast it".
#[test]
fn a_land_sacrificed_as_a_cost_is_no_destruction() {
    let mut w = watched();
    let me = w.g.me;
    let spell = w.g.give(me, TITHE.name, Zone::Hand);
    w.g.main(me);
    w.g.pick(cast(spell));
    // The two lands are alike, so which one pays is not asked.
    let paid = (w.mine.iter()).filter(|&&land| w.g.s.object(land).zone() == Zone::Graveyard);
    assert_eq!(paid.count(), 1);
    assert!(!w.counters(spell));
}

/// The answer would tell the players what the card is.
#[test]
fn a_hidden_card_is_not_read() {
    let mut w = watched();
    let them = w.g.them;
    let spell = w.cast(GAMBLE.name, &[]);
    w.g.on_top(them, LAND.name);
    assert!(!w.counters(spell));
}

/// An answer of no leaves nothing behind: the game is as it is after an ability that does nothing.
#[test]
fn asking_changes_nothing() {
    for name in [
        GUARD_AND_RUIN.name,
        CLEANSING.name,
        TREMOR.name,
        PICK_AND_RAZE.name,
        WRATH.name,
        GAMBLE.name,
    ] {
        let [asked, idle] = [&CARDS, &IDLE_CARDS].map(|cards| {
            let mut w = watched_with(cards);
            assert!(!w.stops(name, &[]), "{name}");
            fingerprint(&w.g.s)
        });
        assert_eq!(asked, idle, "{name}");
    }
}

/// "You" is the controller of the enchanted land, whose ability it is, not of the Aura.
#[test]
fn an_auras_ability_is_the_enchanted_lands() {
    for (target_is_mine, countered) in [(true, true), (false, false)] {
        let mut w = watched();
        let (mine, theirs) = (w.mine, w.theirs);
        let aura = w.g.give(w.g.them, AURA.name, Zone::Battlefield);
        w.g.s.board().attach(aura, mine[0]);
        settle(&mut w.g);
        let target = if target_is_mine { mine[1] } else { theirs[0] };
        let spell = w.cast(RAZE.name, &[target]);
        let d = w.g.decide();
        let granted = (0..d.len())
            .map(Choice::at)
            .find(|&c| {
                matches!(
                    d.candidates.option(c),
                    Some(Opt::Activate { slot, ability })
                        if slot == mine[0] && ability != ObjectAbility::own(0)
                )
            })
            .expect("the enchanted land's ability");
        w.g.choose(granted);
        w.g.pass_both();
        assert_eq!(w.g.s.object(spell).zone() != Zone::Stack, countered);
    }
}

/// With three players, a land of another opponent is not one you control.
#[test]
fn of_three_players_only_the_controllers_lands_count() {
    for (owner, countered) in [(Seat::P0, true), (Seat::P1, false), (Seat::P2, false)] {
        let decks = [DECK; 3];
        let sideboards: [&Decklist; 3] = [&[]; 3];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        let mut put = |player: Seat, name: &str, zone: Zone| {
            let cards = s.zone(ZoneKey::Of(player, Zone::Library));
            let slot = (crate::fixture_slots(cards))
                .find(|&slot| s.definition_name(&t, slot) == name)
                .expect("a card of that name");
            s.board().place(slot, zone).unwrap();
            crate::facade::rederive(&mut s, &t).unwrap();
            slot
        };
        let lands = [Seat::P0, Seat::P1, Seat::P2].map(|p| put(p, LAND.name, Zone::Battlefield));
        let sentry = put(Seat::P0, SENTRY.name, Zone::Battlefield);
        let raze = put(Seat::P0, RAZE.name, Zone::Hand);
        let mut x = Scratch::recording();
        let mut picks = std::collections::VecDeque::from([
            Opt::<Large>::cast(
                raze,
                vellum_card::FaceIx::FRONT,
                vellum_card::Castings::NONE,
            ),
            Opt::Object(lands[owner.index()]),
            Opt::Activate {
                slot: sentry,
                ability: ObjectAbility::own(0),
            },
        ]);
        while !picks.is_empty() || !s.stack().is_empty() {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended");
            };
            let wanted = picks.pop_front().unwrap_or(Opt::Pass);
            let choice = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(wanted)
                        || matches!(wanted, Opt::Object(slot) if d.candidates.object(c) == Some(slot))
                )
                .unwrap_or_else(|| panic!("{wanted:?} not offered in {d:?}"));
            apply(&mut s, &t, &mut x, &mut Replay, choice);
        }
        let kept = s.object(lands[owner.index()]).zone() == Zone::Battlefield;
        assert_eq!(kept, countered, "{owner:?}");
    }
}
