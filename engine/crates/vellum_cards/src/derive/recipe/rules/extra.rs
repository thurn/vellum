//! Late rule openings for player rules (`CANT_WIN_GAME`, `CANT_LOSE_GAME`, `SHROUD`, `HEXPROOF`),
//! bans on targeting a permanent with abilities, extra land plays, cast restrictions, counterspell immunity, activated ability cost reductions,
//! unlock cost changes, creatures that can boast twice, conspire given to spells,
//! and untargeted/non-self unblockable grants. Appended at the end of [`super::rule_openings`] so
//! earlier scenario numbers stay unchanged.

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, Castings, Colors, CostAction, CostedAbilities, Effect,
    FaceIx, Filter, Governed, Objects, PermanentRule, PlayerRules, Seat, TriggerEvent, Types, When,
};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, Assertion, P0, P1};
use vellum_scenario_types::{ME, THEM};

use super::super::acts::{boast, power_up};
use super::super::opening::ninjutsu_opening;
use super::super::spells::conspire_creatures;
use super::super::{Opening, Recipe, open_recipe, source_name};
use super::{
    add_lands_for, cost_partner, grants_unblockable, unblockable_attack, unblockable_attacker,
};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::{names, props};

pub(super) fn openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    for place in Place::of(def) {
        if place == Place::Hand
            && def.front().abilities.iter().any(|a| {
                matches!(
                    a.rule().map(|r| r.what),
                    Some(
                        Governed::BlockAdditional(Objects::AttachedTo, _)
                            | Governed::BlockAdditionalAmount(Objects::AttachedTo, _)
                    )
                )
            })
            && let Some(mut opening) = open_recipe(def, place, Recipe::EnchantThenAttack(P1))
        {
            // Let the enchanted blocker choose the second attacker too.
            opening.permanent(P0, props::VANILLA.card);
            out.push(opening);
        }
        let Place::Battlefield(face) = place else {
            continue;
        };
        for (ability_index, ability) in def.face(face).abilities.iter().enumerate() {
            let index = u8::try_from(ability_index).unwrap_or(u8::MAX);
            if let Some(rule) = ability.rule() {
                match rule.what {
                    Governed::Player(rules) => {
                        player_rule_openings(def, place, rules, out);
                    }
                    Governed::CantTargetWithAbilities(Objects::This) => {
                        targeting_ability_openings(def, place, out);
                    }
                    Governed::ExtraLandPlays(extra) => {
                        extra_land_play_openings(def, place, extra, out);
                    }
                    Governed::CastSpells(filter) if rule.when == When::Never => {
                        cast_ban_openings(def, place, filter, out);
                    }
                    Governed::Counter(Objects::All {
                        zone: Zone::Stack,
                        filter,
                    }) if rule.when == When::Never => {
                        uncounterable_openings(def, place, filter, out);
                    }
                    Governed::AbilityCosts(cost) | Governed::AbilityCostsBy { cost, .. } => {
                        ability_cost_openings(def, place, cost.only, out);
                    }
                    Governed::OfPermanents {
                        rule: PermanentRule::BoastTwice,
                        ..
                    } => out.extend([P0, P1].map(|player| boast(def, place, player, 2))),
                    Governed::UnlockCosts(_) => unlock_cost_openings(def, place, out),
                    Governed::GrantMadness(cards) => {
                        out.extend(super::super::opening::madness::given(def, place, cards));
                    }
                    Governed::GrantConspire(spells) => {
                        given_conspire_openings(def, place, spells, out);
                    }
                    Governed::GrantCasualty { .. } | Governed::GrantFirstCastKeyword { .. } => {
                        super::casualty::openings(def, place, &rule.what, out);
                    }
                    Governed::GrantOffspring { spells, cost } => {
                        let label = "offspring";
                        given_cost_openings(def, place, spells, (label, cost), out);
                    }
                    Governed::GrantStickerKicker { spells, cost } => {
                        let label = "sticker kicker";
                        given_cost_openings(def, place, spells, (label, cost), out);
                    }
                    _ => {}
                }
            }
            if ability.kind() == AbilityKind::Activated
                && let Behavior::Data(effect) = ability.body()
                && effect.any(&|instruction| {
                    matches!(instruction,
                    Effect::ChangeRule { rule, .. } if matches!(rule.what,
                        Governed::BlockedBy { by, .. } if by.targeted_blocker().is_some()))
                })
                && let Some(mut opening) = open_recipe(def, place, Recipe::Attack(P0))
            {
                opening.permanent(P0, props::GREEN_CREATURE.card);
                opening.stimuli.splice(
                    0..0,
                    [
                        Stimulus::Try(Action::activate(P0, source_name(def, place), index)),
                        Stimulus::Aim(ME.targets(props::FLIER.card)),
                    ],
                );
                "restrict one blocker and attack with two creatures".clone_into(&mut opening.label);
                out.push(opening);
            }
            if grants_unblockable(ability) {
                extra_unblockable_openings(def, place, ability, index, out);
            }
        }
    }
}

/// Exercise `CANT_WIN_GAME`, `CANT_LOSE_GAME`, `SHROUD`, and `HEXPROOF` for both players so
/// governed and exempt players attempt the same action.
fn player_rule_openings(
    def: &'static CardDef,
    place: Place,
    rules: PlayerRules,
    out: &mut Vec<Opening>,
) {
    if rules.contains(PlayerRules::FORETELL_ANY_TURN) {
        out.push(super::super::opening::foretell::on_their_turn(def, place));
    }
    if rules.contains(PlayerRules::CANT_WIN_GAME) && def.name != names::THASSAS_ORACLE {
        for player in [P0, P1] {
            let mut opening = Opening::new(
                def,
                place,
                format!("attempt to win with Thassa's Oracle as {player}"),
            );
            opening.own_turn(player);
            opening.permanent(player, names::ISLAND);
            opening.permanent(player, names::ISLAND);
            opening.start.setup.players[player.index()].library = &[];
            opening.cast(def, player, names::THASSAS_ORACLE);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
    if rules.contains(PlayerRules::CANT_LOSE_GAME) && def.name != names::LIGHTNING_BOLT {
        for target in [P0, P1] {
            let mut opening = Opening::new(
                def,
                place,
                format!("deal lethal damage to {target} under can't-lose rule"),
            );
            opening.start.setup.players[target.index()].life = 3;
            opening.permanent(P0, names::MOUNTAIN);
            opening.cast(def, P0, names::LIGHTNING_BOLT);
            opening.stimuli.push(Stimulus::Aim(if target == P0 {
                ME.targets_player(ME)
            } else {
                ME.targets_player(THEM)
            }));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
    if rules.intersects(PlayerRules::SHROUD.union(PlayerRules::HEXPROOF))
        && def.name != names::LIGHTNING_BOLT
    {
        for (caster, target) in [(P0, P0), (P0, P1), (P1, P0), (P1, P1)] {
            if !rules.contains(PlayerRules::HEXPROOF) && caster == P1 {
                continue;
            }
            let mut opening = Opening::new(
                def,
                place,
                format!("bolt {target} from {caster} under player targeting rule"),
            );
            opening.own_turn(caster);
            opening.permanent(caster, names::MOUNTAIN);
            opening.cast(def, caster, names::LIGHTNING_BOLT);
            let aim = match (caster, target) {
                (c, t) if c == P0 && t == P0 => ME.targets_player(ME),
                (c, _) if c == P0 => ME.targets_player(THEM),
                (_, t) if t == P0 => THEM.targets_player(ME),
                _ => THEM.targets_player(THEM),
            };
            opening.stimuli.push(Stimulus::Aim(aim));
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Exercise `Governed::GrantConspire(spells)`: player 0 casts an instant of each color for a given
/// conspire beside two creatures of that color, and then a sorcery and a creature spell of the first
/// color whose instant `spells` accepts. A cast that is not offered is skipped, so a change to the
/// colors or the types shows.
fn given_conspire_openings(
    def: &'static CardDef,
    place: Place,
    spells: Filter,
    out: &mut Vec<Opening>,
) {
    let of = |color: Colors, types: Types| -> Filter {
        let parts = vec![Filter::Colors(color), Filter::Types(types)];
        Filter::All(Vec::leak(parts))
    };
    let accepted = |color| {
        cost_partner(def, P0, of(color, Types::INSTANT), 0)
            .and_then(|card| crate::CARDS.get(card))
            .is_some_and(|card| super::matches(spells, card, P0, Zone::Hand))
    };
    let colors = [
        Colors::WHITE,
        Colors::BLUE,
        Colors::BLACK,
        Colors::RED,
        Colors::GREEN,
    ];
    let first = colors.into_iter().find(|&color| accepted(color));
    let instants = colors.map(|color| (color, Types::INSTANT));
    let others = first.map(|color| [(color, Types::SORCERY), (color, Types::CREATURE)]);
    for (color, types) in instants.into_iter().chain(others.into_iter().flatten()) {
        let Some(card) = cost_partner(def, P0, of(color, types), 0) else {
            continue;
        };
        let Some((one, other)) = conspire_creatures(color) else {
            continue;
        };
        let Some(face) = crate::CARDS.get(card).map(CardDef::front) else {
            continue;
        };
        if card == one || card == other || Castings::room(face) == 0 {
            continue;
        }
        let label = format!("cast {card} for a given conspire");
        let mut opening = Opening::new(def, place, label);
        add_lands_for(&mut opening, P0, card, 1);
        for creature in [one, other] {
            opening.permanent(P0, creature);
            opening.admit(def, creature);
        }
        opening.hand(P0, card);
        opening.admit(def, card);
        opening.stimuli.push(Stimulus::Try(Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE.with_granted(face, 1),
        }));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Exercise `Governed::GrantOffspring { spells, cost }` and `Governed::GrantStickerKicker { spells,
/// cost }`: player 0 casts a creature spell with the granted cost of `keyword` paid.
fn given_cost_openings(
    def: &'static CardDef,
    place: Place,
    spells: Filter,
    (keyword, cost): (&str, vellum_card::ManaCost),
    out: &mut Vec<Opening>,
) {
    let Some(card) = cost_partner(def, P0, spells, 0) else {
        return;
    };
    let Some(face) = crate::CARDS.get(card).map(CardDef::front) else {
        return;
    };
    if Castings::room(face) == 0 {
        return;
    }
    let label = format!("cast {card} for a given {keyword}");
    let mut opening = Opening::new(def, place, label);
    add_lands_for(&mut opening, P0, card, 1);
    let extra =
        usize::from(cost.generic) + cost.symbols.iter().map(|&n| usize::from(n)).sum::<usize>();
    for _ in 0..extra {
        opening.permanent(P0, names::FOREST);
    }
    opening.hand(P0, card);
    opening.admit(def, card);
    opening.stimuli.push(Stimulus::Try(Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_granted(face, 1),
    }));
    opening.stimuli.push(Stimulus::Keep);
    out.push(opening);
}

/// Exercise `Governed::CantTargetWithAbilities(Objects::This)`: each player activates Master
/// Decoy's "{W}, {T}: Tap target creature." on their own turn and aims it at the source. An
/// opponent's can be aimed only at another creature.
fn targeting_ability_openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let tapper = names::MASTER_DECOY;
    if def.name == tapper {
        return;
    }
    for player in [P0, P1] {
        let label = format!("{player} aims an ability at the source");
        let mut opening = Opening::new(def, place, label);
        opening.own_turn(player);
        opening.permanent(player, tapper);
        opening.permanent(player, names::PLAINS);
        opening.admit(def, tapper);
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(player, tapper, 0)));
        opening.stimuli.push(Stimulus::Aim(Action::choose(
            player,
            DecisionKind::Target,
            source_name(def, place),
        )));
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Exercise `Governed::ExtraLandPlays(extra)`. Each player uses all their land plays
/// with one more land in hand so an incorrect limit changes the available actions.
fn extra_land_play_openings(
    def: &'static CardDef,
    place: Place,
    extra: u8,
    out: &mut Vec<Opening>,
) {
    let has_activated = def
        .front()
        .abilities
        .iter()
        .any(|a| a.kind() == AbilityKind::Activated);
    // "Any number" is as good as a few: more than that would not fit a deck.
    let p0_plays = usize::from(extra.min(3)) + 1;
    for (player, plays) in [(P0, p0_plays), (P1, 1)] {
        let mut opening = Opening::new(
            def,
            place,
            format!("play {plays} land(s) with one left in hand as {player}"),
        );
        opening.own_turn(player);
        // Play a land absent from the library. A landfall trigger can mill the top
        // card and make a land of the same name playable from the graveyard.
        let land = names::FOREST;
        let mut hand = vec![land; plays + 1];
        // Keep one castable artifact in hand so priority is not auto-passed when land plays are
        // exhausted: 2 candidates (`Pass` + `Cast(Artifact)`) vs 3 when another land play is legal.
        hand.push(props::ARTIFACT.card);
        opening.start.setup.players[player.index()].hand = Vec::leak(hand);
        opening.admit(def, props::ARTIFACT.card);
        opening.permanent(player, names::ISLAND);
        let play = Action::PlayLand { player, card: land };
        for _ in 0..plays {
            opening.stimuli.push(Stimulus::Try(play));
        }
        if player == P1 || !has_activated {
            // Tried only: an ability that triggers on the land played can empty the hand.
            opening
                .stimuli
                .push(Stimulus::Try(Action::assert(Assertion::Decision {
                    player,
                    kind: DecisionKind::Priority,
                    candidates: 2,
                })));
        }
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
}

/// Exercise `Governed::CastSpells(filter)` with `When::Never`: both players try to cast a
/// matching spell on their own turn, and player 0 also casts a nonmatching spell when `filter`
/// is not `Filter::Any`.
fn cast_ban_openings(def: &'static CardDef, place: Place, filter: Filter, out: &mut Vec<Opening>) {
    for player in [P0, P1] {
        let Some(card) = cost_partner(def, player, filter, 0) else {
            continue;
        };
        let mut opening = Opening::new(
            def,
            place,
            format!("attempt restricted cast of {card} as {player}"),
        );
        opening.own_turn(player);
        add_lands_for(&mut opening, player, card, 1);
        opening.cast(def, player, card);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if filter != Filter::Any {
        let other = Filter::Not(Box::leak(Box::new(filter)));
        if let Some(card) = cost_partner(def, P0, other, 0) {
            let mut opening = Opening::new(
                def,
                place,
                format!("cast exempt spell {card} under cast restriction"),
            );
            add_lands_for(&mut opening, P0, card, 1);
            opening.cast(def, P0, card);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
}

/// Exercise `Governed::Counter(Objects::All { zone: Zone::Stack, filter })` with `When::Never`:
/// each player casts a matching spell into the opponent's `Counterspell`, and player 0 casts a
/// nonmatching spell into `Counterspell` when `filter` is not `Filter::Any`.
fn uncounterable_openings(
    def: &'static CardDef,
    place: Place,
    filter: Filter,
    out: &mut Vec<Opening>,
) {
    if def.name == names::COUNTERSPELL {
        return;
    }
    let counter_case = |player: Seat, responder: Seat, card: &'static str, label: String| {
        let mut opening = Opening::new(def, place, label);
        opening.own_turn(player);
        add_lands_for(&mut opening, player, card, 1);
        opening.permanent(responder, names::ISLAND);
        opening.permanent(responder, names::ISLAND);
        opening.hand(responder, names::COUNTERSPELL);
        opening.admit(def, names::COUNTERSPELL);
        opening.cast(def, player, card);
        opening.stimuli.push(Stimulus::TryRespond(
            responder,
            Action::cast(responder, names::COUNTERSPELL),
        ));
        opening.stimuli.push(Stimulus::Keep);
        opening
    };
    for (player, responder) in [(P0, P1), (P1, P0)] {
        if let Some(card) = cost_partner(def, player, filter, 0) {
            out.push(counter_case(
                player,
                responder,
                card,
                format!("counter {player}'s matching spell {card}"),
            ));
        }
    }
    if filter != Filter::Any {
        let other = Filter::Not(Box::leak(Box::new(filter)));
        if let Some(card) = cost_partner(def, P0, other, 0) {
            out.push(counter_case(
                P0,
                P1,
                card,
                format!("counter P0's nonmatching spell {card}"),
            ));
        }
    }
}

/// Exercise `Governed::UnlockCosts`: each player unlocks the {2}{U} door of a Room whose other
/// door is unlocked, with a land more than the printed cost, so that how much was paid shows.
fn unlock_cost_openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let room = names::CENTRAL_ELEVATOR_PROMISING_STAIRS;
    for player in [P0, P1] {
        let mut opening = Opening::new(def, place, format!("unlock a door as {player}"));
        opening.own_turn(player);
        opening.permanent(player, room);
        opening.admit(def, room);
        for _ in 0..4 {
            opening.permanent(player, names::ISLAND);
        }
        opening.stimuli.push(Stimulus::Try(Action::Unlock {
            player,
            card: room,
            door: names::PROMISING_STAIRS,
        }));
        opening.stimuli.push(Stimulus::Hold);
        out.push(opening);
    }
}

/// Exercise `Governed::AbilityCosts`: activate a `{3}{U}` creature ability for each player,
/// `{2}` and `{1}` creature abilities for player 0 (exposing `less` and `min_mana`), and a
/// `{1}` noncreature artifact ability for player 0 (exposing the source filter). `only` says
/// which abilities the change is about.
fn ability_cost_openings(
    def: &'static CardDef,
    place: Place,
    only: CostedAbilities,
    out: &mut Vec<Opening>,
) {
    if only == CostedAbilities::Ninjutsu {
        for player in [P0, P1] {
            let label = format!("activate a ninjutsu ability as {player}");
            out.push(ninjutsu_opening(def, place, player, &label));
        }
        return;
    }
    if only == CostedAbilities::Foretell {
        out.extend(super::super::opening::foretell::for_less(def, place));
        return;
    }
    if let Some(openings) = limited_ability_openings(def, place, only) {
        out.extend(openings);
        return;
    }
    if only == CostedAbilities::FirstEachTurn {
        first_artifact_ability_openings(def, place, out);
    }
    // Exhaust abilities of {3} and {5}, for a change to what those alone cost.
    let exhausts = [
        (
            P0,
            names::MAI_JADED_EDGE,
            1u8,
            3,
            "activate {3} exhaust ability as P0",
        ),
        (
            P1,
            names::MAI_JADED_EDGE,
            1u8,
            3,
            "activate {3} exhaust ability as P1",
        ),
        (
            P0,
            names::HOG_MONKEY,
            1u8,
            5,
            "activate {5} exhaust ability as P0",
        ),
    ];
    let every = [
        (
            P0,
            names::WITNESS_OF_TOMORROWS,
            0u8,
            4,
            "activate {3}{U} creature ability as P0",
        ),
        (
            P1,
            names::WITNESS_OF_TOMORROWS,
            0u8,
            4,
            "activate {3}{U} creature ability as P1",
        ),
        (
            P0,
            names::BURNOUT_BASHTRONAUT,
            1u8,
            2,
            "activate {2} creature ability as P0",
        ),
        (
            P0,
            names::MERFOLK_CORALSMITH,
            0u8,
            2,
            "activate {1} creature ability as P0",
        ),
        (
            P0,
            names::SHADOWSPEAR,
            0u8,
            2,
            "activate {1} artifact ability as P0",
        ),
    ];
    let exhausts = (exhausts.into_iter()).filter(|_| only == CostedAbilities::Exhaust);
    // An exhaust-only change shows that it spares other abilities with those that ask nothing as
    // they resolve: XMage has no script for a scry's choice here.
    let every = (every.into_iter()).filter(|&(_, card, ..)| {
        only != CostedAbilities::Exhaust || card != names::WITNESS_OF_TOMORROWS
    });
    for (player, card, ability_ix, islands, label) in every.chain(exhausts) {
        if def.name == card {
            continue;
        }
        let mut opening = Opening::new(def, place, label);
        opening.own_turn(player);
        opening.permanent(player, card);
        opening.admit(def, card);
        for _ in 0..islands {
            opening.permanent(player, names::ISLAND);
        }
        opening
            .stimuli
            .push(Stimulus::Try(Action::activate(player, card, ability_ix)));
        opening.stimuli.push(Stimulus::Hold);
        out.push(opening);
    }
}

/// Exercise a change to the cost of boast abilities, or [`CostedAbilities::FirstPowerUpFree`]: with
/// no lands, only a player who may pay {0} can activate a power-up ability. None for another change.
fn limited_ability_openings(
    def: &'static CardDef,
    place: Place,
    only: CostedAbilities,
) -> Option<Vec<Opening>> {
    if only == CostedAbilities::Boast {
        Some([P0, P1].map(|player| boast(def, place, player, 1)).into())
    } else if only == CostedAbilities::FirstPowerUpFree {
        let lands = [(P0, 0), (P0, 5), (P1, 0)];
        Some(
            lands
                .map(|(player, n)| power_up(def, place, player, n))
                .into(),
        )
    } else {
        None
    }
}

/// Exercise [`CostedAbilities::FirstEachTurn`]: each player activates Jayemdae Tome's "{4}, {T}",
/// and player 0 also does so after another artifact's ability, which was the first of the turn.
/// Then Dimir Signet's "{1}, {T}: Add {U}{B}." is the first, with no other mana to pay for it.
fn first_artifact_ability_openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    for (player, before) in [(P0, false), (P1, false), (P0, true)] {
        let which = if before { "second" } else { "first" };
        let label = format!("activate a {{4}} artifact ability {which} as {player}");
        let mut opening = Opening::new(def, place, label);
        opening.own_turn(player);
        opening.permanent(player, names::JAYEMDAE_TOME);
        opening.admit(def, names::JAYEMDAE_TOME);
        for _ in 0..5 {
            opening.permanent(player, names::ISLAND);
        }
        if before {
            opening.permanent(player, names::SHADOWSPEAR);
            opening.admit(def, names::SHADOWSPEAR);
            let first = Action::activate(player, names::SHADOWSPEAR, 1);
            opening.stimuli.push(Stimulus::Try(first));
        }
        let tome = Action::activate(player, names::JAYEMDAE_TOME, 0);
        opening.stimuli.push(Stimulus::Try(tome));
        opening.stimuli.push(Stimulus::Hold);
        out.push(opening);
    }
    // A creature's {2} paid by the first activation of the turn, of a mana ability.
    let mut opening = Opening::new(def, place, "pay {2} with a Signet's {1} ability".to_owned());
    // Without the lands an opening starts with, which would pay in the Signet's place.
    let setup = &mut opening.start.setup.players[P0.index()];
    setup.permanents = Vec::leak(
        (setup.permanents.iter().copied())
            .filter(|permanent| permanent.card == def.name)
            .collect(),
    );
    for card in [names::DIMIR_SIGNET, names::BURNOUT_BASHTRONAUT] {
        opening.permanent(P0, card);
        opening.admit(def, card);
    }
    let paid = Action::activate(P0, names::BURNOUT_BASHTRONAUT, 1);
    opening.stimuli.push(Stimulus::Try(paid));
    opening.stimuli.push(Stimulus::Hold);
    out.push(opening);
}

/// Extra openings for `grants_unblockable`:
/// - Activated abilities that did not tap themselves previously targeted `def` itself, leaving
///   `Objects::This` alive; target another creature instead and attack into two blockers.
/// - Attack-triggered unblockable abilities (like Clammy Prowler) need another attacker beside
///   `def` and two blockers on P1's battlefield.
/// - ETB-triggered unblockable abilities targeting a creature need a second creature on P0's
///   battlefield when cast from hand and two blockers on P1's battlefield.
fn extra_unblockable_openings(
    def: &'static CardDef,
    place: Place,
    ability: &Ability,
    index: u8,
    out: &mut Vec<Opening>,
) {
    if ability.kind() == AbilityKind::Activated
        && !ability.cost().does(CostAction::Tap)
        && let Some(other) = unblockable_attacker(def, ability, true)
    {
        let stimuli = vec![
            Stimulus::Try(Action::activate(P0, source_name(def, place), index)),
            Stimulus::Aim(Action::choose(
                P0,
                vellum_engine::DecisionKind::Target,
                other,
            )),
        ];
        if let Some(mut opening) = unblockable_attack(def, place, Some(other), Some(stimuli)) {
            opening.label = format!("activate unblockable on {other} and attack into two blockers");
            out.push(opening);
        }
    }
    if let Some(trigger) = ability.trigger() {
        if trigger.event == TriggerEvent::Attacks
            && let Some(mut opening) = open_recipe(def, place, Recipe::Attack(P0))
        {
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.admit(def, props::GREEN_CREATURE.card);
            opening.permanent(P1, names::WIND_DRAKE);
            opening.admit(def, names::WIND_DRAKE);
            opening.label = format!("{} with partner into two blockers", opening.label);
            out.push(opening);
        } else if trigger.event == TriggerEvent::Enters
            && !ability.targets().is_empty()
            && def.front().types.contains(Types::CREATURE)
            && let Some(mut opening) = open_recipe(def, Place::Hand, Recipe::Attack(P0))
        {
            opening.permanent(P0, props::GREEN_CREATURE.card);
            opening.admit(def, props::GREEN_CREATURE.card);
            opening.permanent(P1, names::WIND_DRAKE);
            opening.admit(def, names::WIND_DRAKE);
            let mut stimuli = vec![
                Stimulus::Try(Action::cast(P0, def.name)),
                Stimulus::Aim(Action::choose(
                    P0,
                    vellum_engine::DecisionKind::Target,
                    props::GREEN_CREATURE.card,
                )),
            ];
            stimuli.extend(opening.stimuli);
            opening.stimuli = stimuli;
            "cast ETB unblockable targeting partner into two blockers"
                .clone_into(&mut opening.label);
            out.push(opening);
        }
    }
}

/// Puts a second copy of the last card of the first player's hand there, which [`Opening::hand`]
/// does not.
pub(super) fn copy_last_in_hand(out: &mut Opening) {
    let setup = &mut out.start.setup.players[P0.index()];
    if let Some(&card) = setup.hand.last() {
        setup.hand = Vec::leak([setup.hand, &[card]].concat());
    }
}
