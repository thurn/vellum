use super::*;
use crate::ability::Ability;
use crate::characteristics::Types;
use crate::effect::Comparison;
use crate::ids::Zone;
use crate::target::{TargetKind, TargetSpec};
use crate::trigger::Trigger;

/// "Whenever an opponent casts a noncreature spell, if you control an artifact, destroy
/// target tapped land": a filter in each place an ability holds one, some nested.
static ABILITY: Ability = Ability::triggered(&Trigger::casts(
    Players::EachOpponent,
    Filter::Not(&Filter::Types(Types::CREATURE)),
))
.effect(&crate::effect::build::destroy(Objects::All {
    zone: Zone::Battlefield,
    filter: crate::prelude::mana_value_at_most(2),
}))
.targeting(&[TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Tapped, Filter::Types(Types::LAND)]),
)])
.only_if(&Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Whose(&Players::You),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
));

#[test]
fn a_walk_meets_every_filter_of_an_ability_and_those_inside_them() {
    let mut met = Vec::new();
    ABILITY.filters(&mut |filter| met.push(format!("{filter:?}")));
    let outer = |debug: &str| debug.split(['(', ' ']).next().unwrap().to_owned();
    assert_eq!(
        met.iter().map(|debug| outer(debug)).collect::<Vec<_>>(),
        ["All", "Tapped", "Types", "Not", "Types", "Whose", "Stat"]
    );
}

#[test]
fn a_walk_meets_every_counter_kind_placed_by_effects_and_replacements() {
    use crate::continuous::Replacement;
    use crate::counter::CounterKind;
    use crate::effect::PutOnto;
    use crate::effect::build::{add_counters, put_onto_battlefield};

    static PUT: PutOnto = PutOnto {
        objects: Objects::This,
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::Stun, Amount::Fixed(1))],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    };
    static BODY: Effect = Effect::Sequence(&[
        add_counters(Objects::This, CounterKind::Flying, 1),
        put_onto_battlefield(&PUT),
    ]);
    static SPELL: Ability = Ability::spell().effect(&BODY);
    static ENTERS: Ability = Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::Deathtouch,
        &Amount::Fixed(1),
    ));

    let mut placed = Vec::new();
    for ability in [&SPELL, &ENTERS] {
        ability.walk(&mut |node| {
            if let Node::PlacedCounter(kind) = node {
                placed.push(kind);
            }
        });
    }
    assert_eq!(
        placed,
        [
            CounterKind::Flying,
            CounterKind::Stun,
            CounterKind::Deathtouch
        ]
    );
}

/// A modal spell's tokens are made by its modes, which hold their effects apart from the
/// ability's: the card table checks every token `creates` visits against the card's list,
/// so a mode's token it missed reached a game the table had none for.
#[test]
fn what_a_card_creates_includes_what_its_modes_create() {
    use crate::Face;
    use crate::ability::{Modal, Mode};
    use crate::definition::card;

    static TOKEN: CardDef = card("Spawn Token", &[Face::EMPTY]);
    static MAKE: Effect = Effect::CreateTokens {
        player: Players::You,
        token: &TOKEN,
        count: Amount::Fixed(1),
        arrival: crate::Arrival::NONE,
    };
    static SPELL: CardDef = card(
        "Command",
        &[Face::EMPTY.abilities(&[Ability::modal(&Modal {
            tiered: false,
            choose: crate::ModeCount::ONE,
            repeat: false,
            modes: &[Mode::new(&MAKE, &[])],
            extra: None,
            shared: None,
            spree: false,
            escalate: crate::ManaCost::NONE,
        })])],
    );

    let mut made = Vec::new();
    SPELL.creates(&mut |token| made.push(token.name));
    assert_eq!(made, ["Spawn Token"]);
}

/// A card whose only reader of what an instruction recorded is what its reflexive ability
/// carries still has the game record it: the card table learns that from the walk.
#[test]
fn a_walk_meets_what_a_reflexive_ability_carries() {
    use crate::effect::build::{reflexive_carrying, reflexive_carrying_objects};

    static OBJECT: Effect = reflexive_carrying_objects(Condition::Did, 1, &Objects::Discarded);
    static NUMBER: Effect = reflexive_carrying(Condition::Did, 1, &Amount::Count(&Objects::Milled));

    let mut met = Vec::new();
    for effect in [&OBJECT, &NUMBER] {
        effect.walk(&mut |node| {
            if let Node::Objects(objects) = node {
                met.push(format!("{objects:?}"));
            }
        });
    }
    assert_eq!(met, ["Discarded", "Milled"]);
}
