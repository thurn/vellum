//! Mana that pays only for some spells and that its player also keeps until end of turn
//! (`Effect::AddManaKeptRestricted`), with test-only cards. See [CR 106.4]: "Each player's mana
//! pool empties at the end of each step and phase, and the player is said to lose this mana."
//!
//! [CR 106.4]: https://yawgatog.com/resources/magic-rules/#R1064

use vellum_card::effect::build::{
    add_mana_kept_restricted, add_restricted_mana_of_kind, sequence, you,
};
use vellum_card::prelude::{
    Ability, AlsoPays, Amount, CardDef, Castings, Cost, Duration, Face, FaceIx, Filter, ManaColor,
    ManaRestriction, PlayerRules, Types, ZoneSet, card, mana,
};
use vellum_kernel::mana_memory::Keeps;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile, State};

static ARTIFACT_SPELLS: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

/// "{0}: Add {C}{C}. This mana can't be spent to cast nonartifact spells. Until end of turn, you
/// don't lose this mana as steps and phases end. Then add {C}. This mana can't be spent to cast
/// nonartifact spells."
static KEEPER: CardDef = card(
    "Test Keeper",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            add_mana_kept_restricted(
                you(),
                ManaColor::Colorless,
                Amount::Fixed(2),
                Duration::EndOfTurn,
                &ARTIFACT_SPELLS,
            ),
            add_restricted_mana_of_kind(
                you(),
                ManaColor::Colorless,
                Amount::Fixed(1),
                &ARTIFACT_SPELLS,
            ),
        ]))])],
);

static ARTIFACT: CardDef = card(
    "Test Two Mana Artifact",
    &[Face::EMPTY.cost(mana("{2}")).types(Types::ARTIFACT)],
);

static CREATURE: CardDef = card(
    "Test Two Mana Creature",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&KEEPER, &ARTIFACT, &CREATURE, &LAND]);

const DECK: &Decklist = &[
    (4, "Test Keeper"),
    (4, "Test Two Mana Artifact"),
    (4, "Test Two Mana Creature"),
    (28, LAND.name),
];

/// The end of a step of the turn before its cleanup step.
const WITHIN_THE_TURN: Keeps = Keeps {
    combat: false,
    turn: true,
};

/// A game in which the keeper's ability has just resolved, with three mana in the pool.
fn after_the_ability() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let keeper = g.give(me, KEEPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: keeper,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(0)),
    });
    g.pass_both();
    assert_eq!(held(&g.s, &g), [ManaColor::Colorless; 3]);
    g
}

fn held(s: &State, g: &Game) -> Vec<ManaColor> {
    let pool = s.player(g.me).remembered_mana().iter();
    pool.map(|m| m.color).collect()
}

fn cast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    }
}

#[test]
fn the_kept_mana_outlasts_steps_and_ends_with_the_turn() {
    let mut g = after_the_ability();
    g.s.empty_mana_pools(WITHIN_THE_TURN);
    assert_eq!(
        held(&g.s, &g),
        [ManaColor::Colorless; 2],
        "one was not kept"
    );
    g.s.empty_mana_pools(WITHIN_THE_TURN);
    assert_eq!(held(&g.s, &g), [ManaColor::Colorless; 2]);
    g.s.empty_mana_pools(Keeps::default());
    assert!(held(&g.s, &g).is_empty());
}

#[test]
fn the_kept_mana_still_pays_for_no_nonartifact_spell() {
    let mut g = after_the_ability();
    let me = g.me;
    g.s.empty_mana_pools(WITHIN_THE_TURN);
    let artifact = g.give(me, ARTIFACT.name, Zone::Hand);
    let creature = g.give(me, CREATURE.name, Zone::Hand);
    let question = g.current();
    assert!(index_of(&question, cast(creature)).is_none());
    assert!(index_of(&question, cast(artifact)).is_some());
    g.pick(cast(artifact));
    assert!(held(&g.s, &g).is_empty(), "both were spent");
}

/// "That mana becomes black instead" replaces losing mana ([CR 614.1a]), and mana that is kept is
/// not being lost. Once the turn ends it would be, and the mana that became black then is kept by
/// nothing at the next step's end.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[test]
fn a_replacement_of_losing_mana_leaves_the_kept_mana_alone_until_the_turn_ends() {
    let mut g = after_the_ability();
    let becomes_black = PlayerRules::unspent_mana_becomes(ManaColor::Black).unspent_mana();
    (g.s.empty_mana_pools_under(WITHIN_THE_TURN, |_| becomes_black)).unwrap();
    let mut colors = held(&g.s, &g);
    colors.sort_by_key(|color| color.index());
    assert_eq!(
        colors,
        [ManaColor::Black, ManaColor::Colorless, ManaColor::Colorless]
    );
    (g.s.empty_mana_pools_under(Keeps::default(), |_| becomes_black)).unwrap();
    assert_eq!(held(&g.s, &g), [ManaColor::Black; 3]);
    g.s.empty_mana_pools(WITHIN_THE_TURN);
    assert!(held(&g.s, &g).is_empty());
}
