//! An emblem's "Untap all permanents you control during each opponent's untap step" ([CR 502.3])
//! and "You draw a card during each opponent's draw step" ([CR 504.1]), read from the command zone
//! ([CR 114.4]), with test-only cards.
//!
//! [CR 114.4]: https://yawgatog.com/resources/magic-rules/#R1144
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
//! [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041

use vellum_card::ObjectAbility;
use vellum_card::effect::build::{get_emblem, permanents, you, yours};
use vellum_card::prelude::{
    Ability, CardDef, Cost, Face, Governed, LayerSpec, Modification, Objects, Players, RuleChange,
    Types, When, card,
};
use vellum_kernel::static_ability::Unapplied;
use vellum_kernel::table::TableError;

use super::LAND;
use super::cast::Game;
use super::events::advance_to;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{CardTable, Decklist, GameTable, Opt, Profile};
use vellum_kernel::format::Format;

const fn untaps(objects: Objects) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::UntapDuringUntapStepOf {
            objects,
            players: Players::EachOpponent,
        },
        when: When::AsUsual,
    }
}

static DRAWS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::DrawDuringDrawStepOf(Players::EachOpponent),
    when: When::AsUsual,
};

static EMBLEM: CardDef = card(
    "Test Slow Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::rule_change(&untaps(permanents(yours()))),
        Ability::rule_change(&DRAWS),
    ])],
);

/// "{0}: You get the emblem."
static GIVER: CardDef = card(
    "Test Giver",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&get_emblem(you(), &EMBLEM))])],
)
.creating(&[&EMBLEM]);

/// An emblem that would untap itself, which is no permanent.
static ITSELF: CardDef = card(
    "Test Itself Emblem",
    &[Face::EMPTY.abilities(&[Ability::rule_change(&untaps(Objects::This))])],
);
static ITSELF_GIVER: CardDef = card(
    "Test Itself Giver",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&get_emblem(you(), &ITSELF))])],
)
.creating(&[&ITSELF]);

/// 'Enchanted land has "Untap this land during each other player's untap step."'
static BURGEONING: CardDef = card(
    "Test Burgeoning",
    &[Face {
        grants: &[Ability::rule_change(&untaps(Objects::This))],
        ..Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::grant(0)],
            })])
    }],
);

static CARDS: CardTable = CardTable::new(&[&GIVER, &LAND, &BURGEONING]);
static REFUSED: CardTable = CardTable::new(&[&ITSELF_GIVER, &LAND]);
const DECK: &Decklist = &[(2, GIVER.name), (30, LAND.name), (1, BURGEONING.name)];

/// The cards in `player`'s hand.
fn hand(g: &Game, player: crate::facade::ids::Seat) -> u32 {
    g.s.zone(ZoneKey::Of(player, Zone::Hand)).count()
}

/// Two emblems untap the permanents once and draw two cards, all before anyone has priority in the
/// draw step. In their holder's own turn they do nothing.
#[test]
fn emblems_untap_and_draw_in_the_opponents_steps() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let giver = g.give(me, GIVER.name, Zone::Battlefield);
    let mine = g.give(me, LAND.name, Zone::Battlefield);
    let theirs = g.give(them, LAND.name, Zone::Battlefield);
    for _ in 0..2 {
        g.pick(Opt::Activate {
            slot: giver,
            ability: ObjectAbility::own(0),
        });
        g.pass_both();
    }
    assert_eq!(g.s.player(me).emblems().len(), 2);
    for slot in [mine, theirs] {
        g.s.board().set_tapped(slot, true);
    }
    advance_to(&g.t, &mut g.s, &mut g.x, them, TurnStep::PrecombatMain);
    assert!(!g.s.object(mine).is_tapped());
    assert!(!g.s.object(theirs).is_tapped());
    assert_eq!((hand(&g, me), hand(&g, them)), (2, 1));
    g.s.board().set_tapped(theirs, true);
    advance_to(&g.t, &mut g.s, &mut g.x, me, TurnStep::PrecombatMain);
    assert!(g.s.object(theirs).is_tapped());
    assert_eq!(hand(&g, me), 3);
}

/// The land has the ability, so "each other player" is each player but the land's controller,
/// whoever controls what gave it (see CR 109.5).
#[test]
fn a_land_given_the_ability_untaps_in_the_steps_of_its_controllers_opponents() {
    for on_mine in [true, false] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let aura = g.give(me, BURGEONING.name, Zone::Battlefield);
        let (holder, other) = if on_mine { (me, them) } else { (them, me) };
        let [land, plain] = [0, 1].map(|_| g.give(holder, LAND.name, Zone::Battlefield));
        let [attachment, host] = [aura, land].map(|slot| {
            let object = g.s.object_ref(slot);
            g.s.permanent(object).unwrap()
        });
        g.s.attach(attachment, host);
        if !on_mine {
            advance_to(&g.t, &mut g.s, &mut g.x, them, TurnStep::PrecombatMain);
        }
        for slot in [land, plain] {
            g.s.board().set_tapped(slot, true);
        }
        advance_to(&g.t, &mut g.s, &mut g.x, other, TurnStep::PrecombatMain);
        assert!(!g.s.object(land).is_tapped(), "on mine: {on_mine}");
        assert!(g.s.object(plain).is_tapped(), "on mine: {on_mine}");
    }
}

/// The table refuses an emblem that says "this" would untap.
#[test]
fn an_emblem_untaps_only_permanents() {
    let deck: &Decklist = &[(2, ITSELF_GIVER.name), (30, LAND.name)];
    let refused = GameTable::new(Format::CONSTRUCTED, &REFUSED, [deck, deck]);
    assert!(matches!(
        refused,
        Err(TableError::Static {
            unapplied: Unapplied::EmblemAbility,
            ..
        })
    ));
}
