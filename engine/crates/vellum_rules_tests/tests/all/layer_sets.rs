//! Static abilities over the permanents a filter accepts, and "as long as" conditions that
//! read the layer results: each is read as its layer applies, against what the layers before
//! it made of every permanent ([CR 613.1]): "all applicable continuous effects are applied in
//! a series of layers in the following order".
//!
//! [CR 613.1]: https://yawgatog.com/resources/magic-rules/#R6131

use vellum_card::{Amount, Comparison, Condition, Objects, Players};

use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, GameTable, Profile, State, continuous::layers, reference};
use vellum_kernel::format::Format;

use super::LAND;
use super::events::find;

/// "Artifacts you control".
static YOUR_ARTIFACTS: Filter =
    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]);

/// "Creatures you control".
static YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

/// An artifact with no abilities: a 0/0 if it becomes a creature.
static TRINKET: CardDef = CardDef {
    name: "Test Trinket",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A 2/2 creature with mana value 0.
static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// An enchantment's face with these abilities.
const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::ENCHANTMENT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Artifacts you control are creatures in addition to their other types", in layer 4.
static ANIMATOR: CardDef = CardDef {
    name: "Test Animator",
    shape: vellum_card::definition::Shape::Single,
    faces: &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: YOUR_ARTIFACTS,
        },
        condition: None,
        modifications: &[Modification::AddTypes(Types::CREATURE)],
    })])],
    tokens: &[],
};

/// "Creatures you control are artifacts in addition to their other types", in layer 4.
static FORGE: CardDef = CardDef {
    name: "Test Forge",
    shape: vellum_card::definition::Shape::Single,
    faces: &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: YOUR_CREATURES,
        },
        condition: None,
        modifications: &[Modification::AddTypes(Types::ARTIFACT)],
    })])],
    tokens: &[],
};

/// "Untapped creatures with mana value 0 get +0/+3", whoever controls them.
static WALL: CardDef = CardDef {
    name: "Test Wall",
    shape: vellum_card::definition::Shape::Single,
    faces: &[enchantment(&[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Tapped),
                vellum_card::prelude::mana_value_at_most(0),
            ]),
        },
        condition: None,
        modifications: &[Modification::ModifyPt(0, 3)],
    })])],
    tokens: &[],
};

/// "As long as you control two or more creatures, this creature gets +2/+0. As long as it's
/// an artifact, it gets +0/+1": a 0/3.
static CAPTAIN: CardDef = CardDef {
    name: "Test Captain",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(3),
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Count(&Objects::All {
                        zone: Zone::Battlefield,
                        filter: YOUR_CREATURES,
                    }),
                    Comparison::AtLeast,
                    Amount::Fixed(2),
                )),
                modifications: &[Modification::ModifyPt(2, 0)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Is(Objects::This, Filter::Types(Types::ARTIFACT))),
                modifications: &[Modification::ModifyPt(0, 1)],
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable =
    CardTable::new(&[&LAND, &TRINKET, &BEAR, &ANIMATOR, &FORGE, &WALL, &CAPTAIN]);

/// A game in the first player's main phase, each deck holding two of each card.
fn game() -> (GameTable, State) {
    let deck: &[(u8, &str)] = &[
        (2, "Test Trinket"),
        (2, "Test Bear"),
        (2, "Test Animator"),
        (2, "Test Forge"),
        (2, "Test Wall"),
        (2, "Test Captain"),
        (8, "Test Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    (t, s)
}

/// Puts `player`'s `card` onto the battlefield and refreshes the layers, checking them
/// against a recompute from scratch.
fn enters(t: &GameTable, s: &mut State, player: Seat, card: &str) -> Slot {
    let slot = find(s, t, player, card);
    s.board().place(slot, Zone::Battlefield).unwrap();
    refresh(t, s);
    slot
}

fn refresh(t: &GameTable, s: &mut State) {
    layers::refresh(s, t, &mut crate::facade::replacement::event::Sink::off()).unwrap();
    reference::check_references(s, t).unwrap();
}

fn pt(s: &State, slot: Slot) -> (i8, i8) {
    let d = s.derived(slot);
    (d.power, d.toughness)
}

/// A filter may ask whether a permanent is tapped and what its mana value is, which no layer
/// changes, and is read for the controller of the permanent with the ability.
#[test]
fn a_filter_reads_whether_a_permanent_is_tapped_and_its_mana_value() {
    let (t, mut s) = game();
    let bear = enters(&t, &mut s, Seat::P0, "Test Bear");
    let theirs = enters(&t, &mut s, Seat::P1, "Test Bear");
    enters(&t, &mut s, Seat::P0, "Test Wall");
    assert_eq!(pt(&s, bear), (2, 5));
    assert_eq!(pt(&s, theirs), (2, 5));
    let on = s.permanent_at(bear).unwrap();
    let _ = s.set_tapped(on, true);
    assert!(s.is_derived_stale());
    refresh(&t, &mut s);
    assert_eq!(pt(&s, bear), (2, 2));
    assert_eq!(pt(&s, theirs), (2, 5));
}

/// "As long as you control two or more creatures" counts the creatures as the layers before
/// left them, and "as long as it's an artifact" reads its types the same way: a layer 4
/// effect that makes artifacts creatures adds to the count, and one that makes creatures
/// artifacts makes it an artifact.
#[test]
fn a_condition_on_the_layer_results_is_read_as_its_layer_applies() {
    let (t, mut s) = game();
    let captain = enters(&t, &mut s, Seat::P0, "Test Captain");
    assert_eq!(pt(&s, captain), (0, 3));
    enters(&t, &mut s, Seat::P0, "Test Trinket");
    assert_eq!(pt(&s, captain), (0, 3));
    enters(&t, &mut s, Seat::P0, "Test Animator");
    assert_eq!(pt(&s, captain), (2, 3));
    enters(&t, &mut s, Seat::P0, "Test Forge");
    assert_eq!(pt(&s, captain), (2, 4));
    // The opponent's creatures are not "you control".
    let (t, mut s) = game();
    let captain = enters(&t, &mut s, Seat::P0, "Test Captain");
    enters(&t, &mut s, Seat::P1, "Test Bear");
    assert_eq!(pt(&s, captain), (0, 3));
    enters(&t, &mut s, Seat::P0, "Test Bear");
    assert_eq!(pt(&s, captain), (2, 3));
}

/// Protection and hexproof from a quality that a static ability reads off other objects, or
/// that spares what is attached already (see CR 702.11d, CR 702.16).
mod protection {
    use vellum_card::{
        Ability, Amount, CardDef, Colors, CommanderKeyword, Cost, Effect, Face, Keywords,
        LayerSpec, Modification, Objects, Players, Protection, Recipients, SparedAuras, Subtype,
        SubtypeWords, Subtypes, TargetKind, TargetSpec, Types, Words, mana,
    };

    use super::super::LAND;
    use super::super::cast::{Game, object_index};
    use crate::facade::actions::attach;
    use crate::facade::filter::{Evaluate, Filter};
    use crate::facade::ids::Slot;
    use crate::facade::state::Zone;
    use crate::facade::zone::Place;
    use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile, replacement};
    use vellum_card::ObjectAbility;
    use vellum_card::effect::build::target;

    const CREATURE: Filter = Filter::Types(Types::CREATURE);
    const YOUR_ARTIFACTS: Objects = Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    };
    static TO_TARGET: Effect = Effect::DealDamage {
        to: Recipients::Permanents(target()),
        amount: Amount::Fixed(1),
    };
    const PINGS: &[Ability] = &[Ability::activated(Cost::NONE)
        .targeting(&[TargetSpec::one(TargetKind::Permanent, CREATURE)])
        .effect(&TO_TARGET)];

    const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
        CardDef {
            name,
            shape: vellum_card::definition::Shape::Single,
            faces,
            tokens: &[],
        }
    }

    const fn face(types: Types, colors: Colors, abilities: &'static [Ability]) -> Face {
        Face {
            types,
            colors,
            abilities,
            has_mana_cost: true,
            power: Some(2),
            toughness: Some(4),
            ..Face::EMPTY
        }
    }

    const fn attachment(types: Types, subtype: Subtype, own: &'static [Ability]) -> Face {
        Face {
            subtypes: SubtypeWords::new(Subtypes::of(&[subtype])),
            power: None,
            toughness: None,
            ..face(types, Colors::WHITE, own)
        }
    }

    const fn costing(types: Types, cost: &str) -> Face {
        Face {
            cost: mana(cost),
            ..face(types, Colors::NONE, &[])
        }
    }

    const ENCHANT: Ability =
        Ability::spell().targeting(&[TargetSpec::one(TargetKind::Permanent, CREATURE)]);

    static PLAIN: CardDef = card("Test Plain", &[face(Types::CREATURE, Colors::NONE, &[])]);
    static AURA: CardDef = card(
        "Test White Aura",
        &[attachment(Types::ENCHANTMENT, Subtype::Aura, &[ENCHANT])],
    );
    static GEAR: CardDef = card(
        "Test White Gear",
        &[attachment(Types::ARTIFACT, Subtype::Equipment, &[])],
    );
    /// "Enchanted creature has protection from white. This effect doesn't remove Auras and
    /// Equipment you control that are already attached to it."
    static BLESSING: CardDef = card(
        "Test Blessing",
        &[attachment(
            Types::ENCHANTMENT,
            Subtype::Aura,
            &[
                ENCHANT,
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::AddProtection(Protection::Sparing(
                        &Protection::Colors(Colors::WHITE),
                        SparedAuras::Yours,
                    ))],
                }),
            ],
        )],
    );
    /// "Artifacts you control have protection from each mana value among artifacts you control."
    static ARCHITECT: CardDef = card(
        "Test Architect",
        &[face(
            Types::CREATURE,
            Colors::NONE,
            &[Ability::static_ability(&LayerSpec {
                affected: YOUR_ARTIFACTS,
                condition: None,
                modifications: &[Modification::AddProtection(Protection::ManaValuesOf(
                    &YOUR_ARTIFACTS,
                ))],
            })],
        )],
    );
    static RELIC: CardDef = card("Test Relic", &[costing(Types::ARTIFACT, "{2}")]);
    /// An artifact with mana value 0, as a token without a mana cost has.
    static SCRAP: CardDef = card("Test Scrap", &[costing(Types::ARTIFACT, "{0}")]);
    static TWO: CardDef = card("Test Two Drop", &[costing(Types::CREATURE, "{2}")]);
    static THREE: CardDef = card("Test Three Drop", &[costing(Types::CREATURE, "{3}")]);
    static NOTHING: CardDef = card("Test Zero Drop", &[costing(Types::CREATURE, "{0}")]);
    static WARDED: CardDef = card(
        "Test Warded",
        &[Face {
            keywords: Keywords::HEXPROOF_FROM_ARTIFACTS
                .union(Keywords::HEXPROOF_FROM_CREATURES)
                .union(Keywords::HEXPROOF_FROM_ENCHANTMENTS),
            ..face(Types::CREATURE, Colors::NONE, &[])
        }],
    );
    static BEAST: CardDef = card(
        "Test Beast Pinger",
        &[face(Types::CREATURE, Colors::NONE, PINGS)],
    );
    static SHRINE: CardDef = card(
        "Test Shrine Pinger",
        &[face(Types::ENCHANTMENT, Colors::NONE, PINGS)],
    );
    static ROD: CardDef = card(
        "Test Rod Pinger",
        &[face(Types::ARTIFACT, Colors::NONE, PINGS)],
    );
    static ROCK: CardDef = card(
        "Test Rock Pinger",
        &[face(Types::LAND, Colors::NONE, PINGS)],
    );
    static FRIEND: CardDef = card(
        "Test Partner",
        &[face(
            Types::CREATURE,
            Colors::NONE,
            &[Ability::commander_keyword(CommanderKeyword::Partner)],
        )],
    );
    static PAL: CardDef = card(
        "Test Partner With",
        &[face(
            Types::CREATURE,
            Colors::NONE,
            &[Ability::commander_keyword(CommanderKeyword::PartnerWith(
                "Test Partner",
            ))],
        )],
    );
    static BACKGROUND: CardDef = card(
        "Test Background",
        &[face(
            Types::CREATURE,
            Colors::NONE,
            &[Ability::commander_keyword(
                CommanderKeyword::ChooseABackground,
            )],
        )],
    );

    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &PLAIN,
        &AURA,
        &GEAR,
        &BLESSING,
        &ARCHITECT,
        &RELIC,
        &SCRAP,
        &TWO,
        &THREE,
        &NOTHING,
        &WARDED,
        &BEAST,
        &SHRINE,
        &ROD,
        &ROCK,
        &FRIEND,
        &PAL,
        &BACKGROUND,
    ]);

    fn game() -> Game {
        let names = [
            &PLAIN,
            &GEAR,
            &BLESSING,
            &ARCHITECT,
            &RELIC,
            &SCRAP,
            &TWO,
            &THREE,
            &NOTHING,
            &WARDED,
            &BEAST,
            &SHRINE,
            &ROD,
            &ROCK,
            &FRIEND,
            &PAL,
            &BACKGROUND,
        ];
        let mut deck: Vec<(u8, &str)> = names.iter().map(|card| (1, card.name)).collect();
        deck.extend([(3, AURA.name), (6, LAND.name)]);
        Game::with(&CARDS, &deck, Profile::EXACT)
    }

    fn refresh(g: &mut Game) {
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    }

    #[test]
    fn your_attachments_already_there_stay_and_others_fall_off() {
        let mut g = game();
        let host = g.give(g.me, PLAIN.name, Zone::Battlefield);
        let mine = g.give(g.me, AURA.name, Zone::Battlefield);
        let gear = g.give(g.me, GEAR.name, Zone::Battlefield);
        let theirs = g.give(g.them, AURA.name, Zone::Battlefield);
        let blessing = g.give(g.me, BLESSING.name, Zone::Battlefield);
        for attached in [mine, gear, theirs, blessing] {
            g.s.board().attach(attached, host);
        }
        refresh(&mut g);
        // An activation, after which state-based actions are checked.
        let pinger = g.give(g.me, BEAST.name, Zone::Battlefield);
        refresh(&mut g);
        targets(&mut g, pinger);
        for stays in [mine, gear, blessing] {
            assert_eq!(g.s.object(stays).attached_to(), Some(host));
        }
        assert_ne!(g.s.object(theirs).zone(), Zone::Battlefield);
        let later = g.give(g.me, AURA.name, Zone::Battlefield);
        refresh(&mut g);
        assert!(!attach::may_enchant(&g.s, &g.t, later, host));
    }

    #[test]
    fn protection_from_mana_values_follows_the_objects_there_are() {
        let mut g = game();
        g.give(g.me, ARCHITECT.name, Zone::Battlefield);
        let relic = g.give(g.me, RELIC.name, Zone::Battlefield);
        let two = g.give(g.them, TWO.name, Zone::Battlefield);
        let three = g.give(g.them, THREE.name, Zone::Battlefield);
        let zero = g.give(g.them, NOTHING.name, Zone::Battlefield);
        let protected = |g: &mut Game, from: Slot| {
            refresh(g);
            replacement::protected(&g.s, &g.t, relic, from)
        };
        assert!(protected(&mut g, two));
        assert!(!protected(&mut g, three));
        assert!(!protected(&mut g, zero));
        let scrap = g.give(g.me, SCRAP.name, Zone::Battlefield);
        assert!(protected(&mut g, zero));
        g.s.move_object(
            &mut crate::facade::replacement::event::Sink::off(),
            scrap,
            Zone::Graveyard,
            Place::Top,
        )
        .unwrap();
        assert!(!protected(&mut g, zero));
    }

    /// The targets that `source`'s ability offers.
    fn targets(g: &mut Game, source: Slot) -> Vec<Slot> {
        g.pick(Opt::Activate {
            slot: source,
            ability: ObjectAbility::own(0),
        });
        let d = g.current();
        let offered: Vec<Slot> = (0..d.len())
            .filter_map(|i| d.candidates.object(Choice::at(i)))
            .collect();
        loop {
            let d = g.current();
            if d.kind == DecisionKind::Priority {
                break;
            }
            g.choose(object_index(&d, source).unwrap_or(Choice(0)));
        }
        g.pass_both();
        offered
    }

    #[test]
    fn hexproof_from_card_types_refuses_abilities_of_those_sources() {
        let mut g = game();
        let warded = g.give(g.them, WARDED.name, Zone::Battlefield);
        g.give(g.them, PLAIN.name, Zone::Battlefield);
        for (name, allowed) in [
            (BEAST.name, false),
            (SHRINE.name, false),
            (ROD.name, false),
            (ROCK.name, true),
        ] {
            let source = g.give(g.me, name, Zone::Battlefield);
            refresh(&mut g);
            assert_eq!(targets(&mut g, source).contains(&warded), allowed, "{name}");
        }
    }

    #[test]
    fn the_protection_and_partner_filters() {
        let mut g = game();
        let host = g.give(g.me, PLAIN.name, Zone::Battlefield);
        let friend = g.give(g.me, FRIEND.name, Zone::Battlefield);
        let pal = g.give(g.me, PAL.name, Zone::Battlefield);
        let other = g.give(g.me, BACKGROUND.name, Zone::Battlefield);
        let blessing = g.give(g.me, BLESSING.name, Zone::Battlefield);
        refresh(&mut g);
        let passes = |g: &Game, filter: Filter, slot: Slot| {
            filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
        };
        for (slot, partner) in [(friend, true), (pal, true), (other, false), (host, false)] {
            assert_eq!(passes(&g, Filter::HasPartner, slot), partner);
        }
        assert!(!passes(&g, Filter::HasProtection, host));
        g.s.board().attach(blessing, host);
        refresh(&mut g);
        assert!(passes(&g, Filter::HasProtection, host));
        assert!(!passes(&g, Filter::HasProtection, friend));
    }
}
