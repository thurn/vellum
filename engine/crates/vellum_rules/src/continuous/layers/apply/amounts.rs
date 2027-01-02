//! The amounts a static ability's change reads as its layer applies: "+X/+0, where X is your
//! speed", "is equal to the number of cards in your hand".
//!
//! Implements: none. An amount has no rule of its own: `apply` says when each layer reads one.

use vellum_kernel::derive::Rederive;
use vellum_kernel::query::{ExiledCards, PtStat};
use vellum_kernel::static_ability::{self, GraveyardScope, HandScope};

use vellum_card::{Amount, CounterKind, PaidAmount, Stat, Zone};

use super::Reader;
use super::filtering::{
    count_attached, count_counters, count_kin, count_named_as_exiled, count_namesakes,
    count_others, count_others_counters, count_permanents, devotion, greatest_mana_value, party,
    passes,
};
use super::symbols::{mana_symbols, total_mana_value};
use crate::PlayerSet;
use crate::card::{Colors, Objects};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::ObjectRef;
use crate::table::GameTable;

/// An amount from the perspective of `by` reads the types and controllers left by layers 2 to 6.
/// "Its mana value" reads `member` (see [CR 202.3]): "The mana value of an object is a number equal
/// to the total amount of mana in its mana cost, regardless of color." No layer changes it. "Its
/// creature types" reads `member` too.
/// The card table admits only amounts supported by `static_ability::read_amounts`.
///
/// [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
#[allow(
    clippy::match_wildcard_for_single_variants,
    reason = "the guards pick amounts by shape"
)]
pub(super) fn defined<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    amount: &Amount,
    by: Reader,
    member: Option<L::Slot>,
) -> Result<usize, Full> {
    Ok(match *amount {
        Amount::Fixed(n) => usize::from(n),
        Amount::Times(n, amount) => usize::from(n)
            .checked_mul(defined(s, t, amount, by, member)?)
            .ok_or(Full::here())?,
        Amount::ManaValue(Objects::Those) => {
            usize::try_from(s.mana_value(t, read_member(member))).map_err(|_| Full::here())?
        }
        // "X is this Equipment's mana value": of the permanent with the ability, not of the one it is
        // attached to.
        Amount::ManaValue(Objects::This) => {
            let Some(at) = by.at else {
                unreachable!("the card table refuses an emblem's ability that reads a mana value");
            };
            usize::try_from(s.mana_value(t, s.battlefield()[at])).map_err(|_| Full::here())?
        }
        // "The number of creatures it devoured" (see CR 702.82b), of the permanent with the ability.
        Amount::Devoured(Objects::This) => {
            use vellum_kernel::Number as _;
            let devoured = by
                .at
                .map_or(0, |at| s.devoured_of(s.battlefield()[at]).to_i64());
            usize::try_from(devoured).map_err(|_| Full::here())?
        }
        // "The life paid as it entered" (see CR 607.2g), of the permanent with the ability: 0 for one
        // that became a copy later, unless life was paid as it entered
        // for an ability of its own.
        Amount::Paid(PaidAmount::EntryLifePaid(Objects::This)) => {
            let paid = (by.at)
                .and_then(|at| s.entry_life_paid(s.battlefield()[at]))
                .map_or(0, vellum_kernel::Number::to_i64);
            usize::try_from(paid).map_err(|_| Full::here())?
        }
        // "The total power of the exiled cards used to craft it" (see CR 702.167c), "the exiled
        // creature card's toughness" (see CR 607.2a). A card there whose own ability defines its
        // power counts what the layers so far have left.
        Amount::Power(ref objects) if let Some(cards) = ExiledCards::of(objects) => {
            exiled_total(s, t, exiling(s, by, member), (cards, PtStat::Power))?
        }
        Amount::Toughness(ref objects) if let Some(cards) = ExiledCards::of(objects) => {
            exiled_total(s, t, exiling(s, by, member), (cards, PtStat::Toughness))?
        }
        // "The exiled card's mana value", which no layer changes.
        Amount::ManaValue(Objects::ExiledWithThis) => {
            s.exiled_mana_value(t, exiling(s, by, member))
        }
        Amount::ManaValue(ref objects)
            if let Some(filter) = static_ability::permanents_or_others(objects) =>
        {
            total_mana_value(s, t, filter, matches!(objects, Objects::Other(_)), by)
        }
        Amount::Distinct(vellum_card::Quality::Color, Objects::ExiledWithThis) => {
            s.exiled_colors_count(t, exiling(s, by, member))
        }
        // "Its creature types", as layer 4 left the permanent (see CR 205.3m).
        Amount::CreatureTypesOf(Objects::Those) => {
            let at = (s.battlefield_position(read_member(member)))
                .expect("a layer changes a permanent on the battlefield");
            s.rows()[at].subtypes.creature_type_count(t.subtypes())
        }
        // "For each of its colors", as layer 5 left the permanent (see CR 105.2).
        Amount::ColorsOf(Objects::Those) => {
            let at = (s.battlefield_position(read_member(member)))
                .expect("a layer changes a permanent on the battlefield");
            s.rows()[at].colors.0.count_ones() as usize
        }
        // The toughness that the effects and counters of layer 7c before this one left the permanent
        // (`super::super::own_toughness`). A negative one reads as 0 (see CR 107.1b).
        Amount::Toughness(Objects::Those) => {
            use vellum_kernel::Number as _;
            let at = (s.battlefield_position(read_member(member)))
                .expect("a layer changes a permanent on the battlefield");
            usize::try_from(s.rows()[at].toughness.to_i64()).unwrap_or(0)
        }
        Amount::Difference(a, b) => {
            defined(s, t, a, by, member)?.saturating_sub(defined(s, t, b, by, member)?)
        }
        ref sized if let Some(filters) = static_ability::host_attacking(sized) => {
            super::filtering::count_by_hosts_attack(s, t, filters, by)
        }
        // "For each time it has attacked this turn", of each permanent the ability affects.
        Amount::AttacksThisTurn(Objects::Those) => {
            use vellum_kernel::Number as _;
            usize::try_from(s.attacks_this_turn(read_member(member)).to_i64())
                .map_err(|_| Full::here())?
        }
        // "The greatest number noted for it this turn", of the permanent with the ability.
        Amount::GreatestExiledThisTurn(Objects::This) => {
            use vellum_kernel::Number as _;
            let noted = by.at.map_or(0, |at| {
                s.greatest_exiled(s.object_ref(s.battlefield()[at]))
                    .to_i64()
            });
            usize::try_from(noted).map_err(|_| Full::here())?
        }
        // "The greatest number of stored results on it of the same value", of the permanent with the
        // ability. Storing or rerolling one marks the results stale.
        Amount::LargestStoredResultGroup(Objects::This) => by
            .at
            .map_or(0, |at| s.largest_stored_group(s.battlefield()[at])),
        // "For each name sticker on this Aura with eight or more letters": the stickers on the
        // permanent with the ability. Putting one on it marks the results stale.
        Amount::NameStickers {
            on: Some(Objects::This),
            metric,
        } => (by.at).map_or(0, |at| s.counted_on_stickers(s.battlefield()[at], metric)),
        // "For each point of bushido it has", of each permanent the ability affects.
        Amount::BushidoPoints(Objects::Those) => bushido_points(s, t, by, member)?,
        // "The number of [kind] counters on it", of each permanent the ability affects.
        Amount::Counters(Objects::Those, kind) => {
            use vellum_kernel::Number as _;
            usize::try_from(s.counters_of(read_member(member), kind).to_i64()).unwrap_or(0)
        }
        Amount::AtMost(most, amount) => defined(s, t, amount, by, member)?.min(usize::from(most)),
        Amount::Plus(n, amount) => defined(s, t, amount, by, member)?
            .checked_add(usize::from(n))
            .ok_or(Full::here())?,
        Amount::Sum(a, b) => defined(s, t, a, by, member)?
            .checked_add(defined(s, t, b, by, member)?)
            .ok_or(Full::here())?,
        Amount::DividedBy { of, by: divisor } => {
            defined(s, t, of, by, member)? / usize::from(divisor)
        }
        Amount::Half { of, round_up } => {
            let whole = defined(s, t, of, by, member)?;
            if round_up {
                whole.div_ceil(2)
            } else {
                whole / 2
            }
        }
        Amount::Fraction {
            of,
            divisor,
            round_up,
        } => {
            let whole = defined(s, t, of, by, member)? as u64;
            usize::try_from(vellum_card::fraction(whole, divisor, round_up)).unwrap_or(usize::MAX)
        }
        // "For each other creature you control with the same name as that creature".
        Amount::Count(objects @ Objects::Other(_))
            if let Some(parts) = static_ability::namesakes(objects) =>
        {
            count_namesakes(s, t, parts, read_member(member), by)
        }
        // "For each land on the battlefield with the same name as the exiled card".
        Amount::Count(objects) if let Some(parts) = static_ability::named_as_exiled(objects) => {
            count_named_as_exiled(s, t, parts, exiling(s, by, member), by)
        }
        // "For each other creature you control that shares a creature type with it".
        Amount::Count(objects) if let Some(parts) = static_ability::kin(objects) => {
            count_kin(s, t, parts, read_member(member), by)
        }
        // "For each Equipment attached to it".
        Amount::Count(objects) if let Some(parts) = static_ability::attached_to_it(objects) => {
            count_attached(s, t, parts, read_member(member), by)
        }
        // "The number of other Skeletons you control", of each permanent the ability affects.
        Amount::Count(objects) if let Some(filter) = static_ability::others_than_it(objects) => {
            count_others(s, t, filter, read_member(member), by)
        }
        // "For each other Rat you control" leaves out the permanent with the ability.
        Amount::Count(
            objects @ &(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }
            | Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            })),
        ) => count_permanents(s, t, filter, matches!(objects, Objects::Other(_)), by),
        // "The number of +1/+1 counters on lands you control": layers 2 to 6 settled which
        // permanents those are.
        Amount::Counters(
            Objects::All {
                zone: Zone::Battlefield,
                filter,
            },
            kind,
        ) => count_counters(s, t, filter, kind, by),
        // "For each +1/+1 counter on other creatures you control", of each permanent the ability
        // affects: its own counters are left out.
        Amount::Counters(objects, kind)
            if let Some(filter) = static_ability::others_than_it(&objects) =>
        {
            count_others_counters(s, t, (filter, kind), read_member(member), by)
        }
        // "Each color among Allies you control", as layer 5 left them (see [CR 105.2]): "An object
        // can be one or more of the five colors, or it can be no color at all." "Among other
        // legendary permanents you control" leaves out the permanent with the ability. "The number
        // of basic land types among lands you control", as layer 4 left them, and "the number of
        // differently named lands you control".
        //
        // [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
        Amount::Distinct(
            quality @ (vellum_card::Quality::Color
            | vellum_card::Quality::BasicLandType
            | vellum_card::Quality::Name),
            objects @ &(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }
            | Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            })),
        ) => {
            let left_out = if matches!(objects, Objects::Other(_)) {
                by.at
            } else {
                None
            };
            let passing = || {
                (0..s.battlefield().len())
                    .filter(|&i| left_out != Some(i) && passes(s, t, filter, i, by))
            };
            if quality == vellum_card::Quality::Color {
                let colors =
                    passing().fold(Colors::NONE, |colors, i| colors.union(s.rows()[i].colors));
                colors.0.count_ones() as usize
            } else if quality == vellum_card::Quality::Name {
                s.names_among(t, passing().map(|i| s.battlefield()[i]))
            } else {
                let has = |subtype| {
                    passing().any(|i| s.rows()[i].subtypes.contains(t.subtypes(), subtype))
                };
                vellum_kernel::query::basic_land_types_among(has)
            }
        }
        Amount::Greatest(
            Stat::ManaValue,
            objects @ &(Objects::All {
                zone: Zone::Battlefield,
                filter,
            }
            | Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter,
            })),
        ) => greatest_mana_value(s, t, filter, matches!(objects, Objects::Other(_)), by)?,
        Amount::Greatest(Stat::ManaValue, &Objects::And(a, b)) => {
            let left = defined(s, t, &Amount::Greatest(Stat::ManaValue, a), by, member)?;
            let right = defined(s, t, &Amount::Greatest(Stat::ManaValue, b), by, member)?;
            left.max(right)
        }
        // "The greatest mana value among cards in your graveyard". Cards entering and leaving
        // graveyards mark the results stale.
        Amount::Greatest(Stat::ManaValue, objects)
            if let Some((scope, filter)) = static_ability::graveyard_cards(objects) =>
        {
            let (scope, you) = graveyard_scope(s, scope, by);
            s.greatest_graveyard_mana_value(t, scope, you, filter, &by.words)
        }
        // "The greatest power among creature cards in your graveyard". A card there whose own
        // ability defines its power counts what the layers so far have left.
        Amount::Greatest(Stat::Power, _)
            if let Some((scope, filter)) = static_ability::greatest_graveyard_power(amount) =>
        {
            let (scope, you) = graveyard_scope(s, scope, by);
            let full = std::cell::Cell::new(None);
            let read = |card, amount: &Amount, you, words: &vellum_card::Words| {
                of_card(s, t, (card, amount), you, words).unwrap_or_else(|error| {
                    full.set(Some(error));
                    0
                })
            };
            let power = s.greatest_graveyard_power(t, scope, you, filter, &by.words, &read);
            full.get().map_or(Ok(power), Err)?
        }
        // "The number of unlocked doors among Rooms you control", of the permanents as layers
        // 2 to 6 left them. Unlocking or locking a door marks the results stale
        // (`State::change_door`).
        Amount::UnlockedDoors(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) => {
            let rooms = (0..s.battlefield().len())
                .filter(|&i| passes(s, t, filter, i, by))
                .map(|i| s.battlefield()[i])
                .collect();
            usize::try_from(s.unlocked_doors(t, rooms)).map_err(|_| Full::here())?
        }
        // "The number of cards exiled with it" (see CR 607.2a).
        Amount::Count(objects) if let Some(cards) = ExiledCards::of(objects) => {
            usize::try_from(s.exiled_with_count(t, exiling(s, by, member), cards))
                .map_err(|_| Full::here())?
        }
        // "For each counter on it", of the permanent with the ability.
        Amount::AllCounters(Objects::This) => by
            .at
            .map_or(0, |at| s.all_counters_on_each(s.battlefield()[at])),
        // "For each counter on it", of the permanent that the one with the ability is attached to.
        Amount::AllCounters(Objects::AttachedTo) => (by.at)
            .and_then(|at| s.object(s.battlefield()[at]).attached_to())
            .filter(|&host| s.battlefield_position(host).is_some())
            .map_or(0, |host| s.all_counters_on_each(host)),
        // "For each of its colors", of the permanent that the one with the ability is attached to,
        // as layer 5 left it (see CR 105.2). The bonus applies in layer 7c (see CR 613.4c).
        Amount::ColorsOf(Objects::AttachedTo) => (by.at)
            .and_then(|at| s.object(s.battlefield()[at]).attached_to())
            .and_then(|host| s.battlefield_position(host))
            .map_or(0, |host| s.rows()[host].colors.0.count_ones() as usize),
        // "The number of cards you own in exile", "the number of cards with flashback you own in
        // exile" and "each card your opponents own in exile", for the controller as layer 2 left
        // the permanent.
        Amount::Count(objects)
            if let Some((owners, quality)) = static_ability::exiled_owned(objects) =>
        {
            s.exiled_cards_of(t, by.you, owners, quality, &by.words)
        }
        // "For each opponent whose life total is less than half their starting life total", of the
        // controller as layer 2 left the permanent.
        ref counted if let Some(threshold) = static_ability::LifeThreshold::of(counted) => {
            threshold.count(s, by.you, &|player| {
                i64::from(t.format().starting_life(player))
            })
        }
        // "Each foretold card you own in exile".
        Amount::Count(objects) if crate::filter::foretold_you_own(objects) => {
            s.foretold_cards_owned(Some(by.you))
        }
        ref most if static_ability::most_in_an_opponents_hand(most) => {
            s.most_cards_in_an_opponents_hand(Some(by.you), None)
        }
        // The permanents of the defending player while it is attacking, and else its controller's.
        // Each attack and each end of one marks the results stale
        // ([`static_ability::Inputs::ATTACKERS`]).
        ref sized if let Some((attacking, otherwise)) = static_ability::while_attacking(sized) => {
            let attacks = (by.at).is_some_and(|at| s.object(s.battlefield()[at]).is_attacking());
            let count = if attacks { attacking } else { otherwise };
            defined(s, t, count, by, member)?
        }
        // "For each graveyard with seven or more cards in it". Cards entering and leaving
        // graveyards mark the results stale.
        ref graveyards if let Some(counted) = static_ability::graveyards_with(graveyards) => {
            s.graveyards_counted(t, counted, Some(by.you), &by.words)
        }
        Amount::Count(objects) if let Some(scope) = HandScope::of(objects) => {
            if scope == HandScope::AttachedController {
                s.cards_in_hand_scope(HandScope::Controller, hosts_controller(s, by), None)
            } else {
                let chosen = (by.at).and_then(|at| s.chosen_player(s.battlefield()[at]));
                s.cards_in_hand_scope(scope, Some(by.you), chosen)
            }
        }
        // "The number of other creature cards in your graveyard", without the card with the ability:
        // it is `member` where a card off the battlefield defines its own power.
        Amount::Count(objects)
            if let Some((scope, filter)) = static_ability::other_graveyard_cards(objects) =>
        {
            let (scope, you) = graveyard_scope(s, scope, by);
            match by.at.map(|at| s.battlefield()[at]).or(member) {
                Some(it) => s.other_graveyard_cards_passing(t, it, (scope, filter), you, &by.words),
                None => s.graveyard_cards_passing(t, scope, you, filter, &by.words),
            }
        }
        Amount::Count(objects) => {
            let (scope, filter) = static_ability::graveyard_cards(objects)
                .expect("card table checks graveyard amounts");
            let (scope, you) = graveyard_scope(s, scope, by);
            s.graveyard_cards_passing(t, scope, you, filter, &by.words)
        }
        Amount::Distinct(vellum_card::Quality::CardType, objects) => {
            let scope = GraveyardScope::of(objects).expect("card table checks graveyard amounts");
            let (scope, you) = graveyard_scope(s, scope, by);
            s.card_types_in_graveyard_scope(t, scope, you)
        }
        Amount::Devotion {
            players: crate::card::Players::You,
            colors,
        } => devotion(s, t, by.words.colors_of(colors), by.you),
        Amount::ManaSymbols { objects, colors } => {
            mana_symbols(s, t, (&objects, by.words.colors_of(colors)), by, member)
        }
        Amount::Party(crate::card::Players::You) => party(s, t, by.you),
        // "Your life total", of the controller as layer 2 left the permanent. A life change
        // marks the results stale ([`static_ability::Inputs::LIFE`]). A negative total reads
        // as 0 (see CR 107.1b).
        Amount::Life(crate::card::Players::You) => {
            use vellum_kernel::Number as _;
            usize::try_from(s.player(by.you).life().to_i64()).unwrap_or(0)
        }
        // "Your speed", of the controller as layer 2 left the permanent, 0 for a player with none
        // (see CR 702.179f: "If that player has no speed, their speed is 0 for the purpose of an
        // effect that refers to speed."). A change of speed marks the results stale
        // (`State::set_speed`).
        Amount::Speed(crate::card::Players::You) => usize::from(s.speed(by.you)),
        // "Each unspent green mana you have", of the controller as layer 2 left the permanent. A
        // change of anyone's pool marks the results stale ([`static_ability::Inputs::UNSPENT_MANA`]).
        Amount::UnspentManaOf(crate::card::Players::You, color) => {
            usize::try_from(s.player(by.you).unspent_mana_of(color)).unwrap_or(0)
        }
        // "For each differently named dungeon you've completed" (see CR 309.7). Completing one
        // marks the results stale (`State::complete_dungeon`).
        Amount::CompletedDungeonsDistinct(crate::card::Players::You) => {
            usize::from(s.dungeon_place(by.you).completed_distinct())
        }
        // "For each opponent you have": a player who has left the game is no longer one (see
        // CR 800.4a), and leaving marks the results stale (`State::mark_left`).
        Amount::PlayerCount(crate::card::Players::EachOpponent) => {
            s.opponents_of(by.you).count() as usize
        }
        // "For each player who has lost the game" (see CR 104.3, see CR 800.4a).
        Amount::PlayersLost => s.players_lost_count(),
        Amount::RemovedFromDraft(card) => t.draft_notes(by.you, card).removed.into(),
        Amount::HighestNotedInDraft(card) => t.draft_notes(by.you, card).highest.into(),
        // "For each time you've cast your commander from the command zone this game" (see CR 903.8),
        // of the controller as layer 2 left the permanent. Casting one marks the results stale
        // (`State::count_commander_cast`).
        Amount::CommanderCasts(crate::card::Players::You) => {
            usize::try_from(s.commander_casts(by.you)).unwrap_or(usize::MAX)
        }
        // "The greatest mana value among your commanders" (see CR 903.3): every commander the
        // player owns in any zone, including one another player controls, using its current
        // mana value (such as after becoming a copy on the battlefield).
        Amount::GreatestCommanderManaValue(crate::card::Players::You) => {
            let greatest = s
                .commanders_of(by.you)
                .one_per_stack()
                .fold(0u64, |best, card| {
                    best.max(s.mana_value(t, s.permanent_of(card)))
                });
            usize::try_from(greatest).unwrap_or(usize::MAX)
        }
        // "For each +1/+1 counter on this Equipment": the counters on the permanent with the
        // ability, which no layer changes.
        Amount::Counters(Objects::This, kind) => {
            use vellum_kernel::Number as _;
            let Some(at) = by.at else {
                unreachable!("the card table refuses an emblem's ability that counts counters");
            };
            usize::try_from(s.counters_of(s.battlefield()[at], kind).to_i64()).unwrap_or(0)
        }
        // "The number of slime counters on Gutter Grime": the counters on the permanent that
        // created the token, none once it has left (see CR 201.5a and see CR 400.7).
        Amount::Counters(Objects::Creator, kind) => (by.at)
            .and_then(|at| s.created_by(s.battlefield()[at]))
            .map_or(0, |creator| s.counters_on_each(creator, kind)),
        // An X/X token's characteristic-defining ability reads the X it remembers from the
        // effect that created it (`Ability::sized_by_x`), which the card table admits only for
        // the permanent itself.
        Amount::X => {
            let Some(at) = by.at else {
                unreachable!("the card table admits X only in a permanent's own definition");
            };
            usize::try_from(vellum_kernel::UnsignedNumber::to_u64(
                s.x_of(s.battlefield()[at]),
            ))
            .map_err(|_| Full::here())?
        }
        // "The life you've lost this turn", of the controller as layer 2 left the permanent:
        // each change marks the results stale while a static ability reads a tally
        // (`vellum_kernel`'s `Tallies::in_layers`).
        Amount::Tally(players, tally, span) => {
            usize::try_from(s.tally_for(t, by.you, players, tally, span)).unwrap_or(0)
        }
        // "For each poison counter your opponents have": your opponents are those of the controller as
        // layer 2 left the permanent. A change of a player's counters marks the results stale
        // (`static_ability::Inputs::PLAYER_COUNTERS`).
        Amount::PlayerCounters(crate::card::Players::You, kind) => {
            count_player_counters(s, PlayerSet::only(by.you), kind)
        }
        Amount::PlayerCounters(crate::card::Players::EachOpponent, kind) => {
            count_player_counters(s, s.opponents_of(by.you), kind)
        }
        Amount::ThatMany
        | Amount::Paid(
            PaidAmount::CountersPaid
            | PaidAmount::TotalPowerPaid
            | PaidAmount::CrewPaymentCount
            | PaidAmount::LifePaidToActivate(_)
            | PaidAmount::EntryLifePaid(_)
            | PaidAmount::TimesReplicated
            | PaidAmount::SacrificedForSpell
            | PaidAmount::EmergeToughness
            | PaidAmount::TimesPaid(_)
            | PaidAmount::TimesKicked
            | PaidAmount::TimesKickedOf(_)
            | PaidAmount::CrewersThisTurn
            | PaidAmount::ColorsSpent
            | PaidAmount::ColorsSpentOf(_)
            | PaidAmount::ActivationColorsSpent
            | PaidAmount::ActivationManaFrom(_)
            | PaidAmount::ManaSpentFrom { .. }
            | PaidAmount::ManaSpentFromType { .. }
            | PaidAmount::SnowManaSpent
            | PaidAmount::UpkeepManaSpent(_)
            | PaidAmount::ManaSpentOnEntrants
            | PaidAmount::ColorSpentOnX(_)
            | PaidAmount::ColorSpent(..)
            | PaidAmount::ManaSpent(_),
        )
        | Amount::KeptOnTop
        | Amount::DistinctDieResults
        | Amount::ChosenBefore
        | Amount::NontokensExiledThisWay
        | Amount::CountersPutThisWay
        | Amount::GreatestMovedManaValue
        | Amount::DestroyedMatching(_)
        | Amount::SacrificedMatching(_)
        | Amount::PowerExiledMatching(_)
        | Amount::Votes(_)
        | Amount::VotesReceived
        | Amount::DestroyedThisWay
        | Amount::ManaValueDestroyed
        | Amount::Carried
        | Amount::ThoseOf(_)
        | Amount::BushidoPoints(_)
        | Amount::ShuffledFor(_)
        | Amount::DiscardedThisWayBy(_)
        | Amount::LifePaidThisWayBy(_)
        | Amount::ManaPaidThisWayBy(_)
        | Amount::Power(_)
        | Amount::Toughness(_)
        | Amount::Devoured(_)
        | Amount::DevouredMatching(..)
        | Amount::TimesMutated(_)
        | Amount::CastsOfCommander(_)
        | Amount::Divided { .. }
        | Amount::DividedEvenly { .. }
        | Amount::Quotient(..)
        | Amount::PlayersAttacked
        | Amount::UnspentMana(_)
        | Amount::UnspentManaOf(..)
        | Amount::ExcessDamage(_)
        | Amount::GreatestSharingCreatureType(_)
        | Amount::AbilitiesAmong(..)
        | Amount::UnlockedDoors(_)
        | Amount::ManaValue(_)
        | Amount::TotalToxic(_)
        | Amount::StickerTotal { .. }
        | Amount::ColorsOf(_)
        | Amount::ChosenColorsOf(_)
        | Amount::CreatureTypesOf(_)
        | Amount::NotedTypes(_)
        | Amount::NameStickers { .. }
        | Amount::TypeWordCount(_)
        | Amount::GenericInCost(_)
        | Amount::Counters(..)
        | Amount::AllCounters(_)
        | Amount::MatchingManaValues(_)
        | Amount::AllPlayerCounters(_)
        | Amount::BasePower(_)
        | Amount::OfEach(_)
        | Amount::PlayerCounters(..)
        | Amount::Life(_)
        | Amount::Most(..)
        | Amount::Fewest(..)
        | Amount::PlayersWithMore(..)
        | Amount::PlayersWithAtLeastMore(..)
        | Amount::PlayersWho(..)
        | Amount::Devotion { .. }
        | Amount::If { .. }
        | Amount::Speed(_)
        | Amount::CompletedDungeonsDistinct(_)
        | Amount::PlayerCount(_)
        | Amount::NotedLifeTotal(_)
        | Amount::StartingLife(_)
        | Amount::LifeAsTurnBegan(_)
        | Amount::UntappedLandsAsTurnBegan(_)
        | Amount::LandsPlayedThisTurn(_)
        | Amount::CommanderCasts(_)
        | Amount::GreatestCommanderManaValue(_)
        | Amount::IdentityColors(_)
        | Amount::TimesResolvedThisTurn
        | Amount::SpellsCastBefore
        | Amount::YourInstantsAndSorceriesCastBefore
        | Amount::InstantsAndSorceriesCastBefore
        | Amount::GreatestDamageThisTurn
        | Amount::ModesChosen
        | Amount::TriggeringX
        | Amount::TriggeringTargets
        | Amount::PermanentAndSpellColorsThisTurn
        | Amount::ChosenNumber
        | Amount::NotedOnSpell(_)
        | Amount::TwoToTheX
        | Amount::DamageTakenThisTurn(_)
        | Amount::TimesRegeneratedThisTurn(_)
        | Amount::DamageTakenFromThisTurn { .. }
        | Amount::DamageTakenThisTurnFrom(..)
        | Amount::DamageBySourceThisTurn(_)
        | Amount::AttacksThisTurn(_)
        | Amount::GreatestExiledThisTurn(_)
        | Amount::LargestStoredResultGroup(_)
        | Amount::DamageDealtByThisToPlayerThisTurn(_)
        | Amount::AsCast(_)
        | Amount::AbsoluteDifference(..)
        | Amount::DieResult
        | Amount::AttachedToRecipient(_)
        | Amount::WereAttached(_)
        | Amount::WerePermanents(_)
        | Amount::Greatest(..)
        | Amount::Least(..)
        | Amount::Distinct(..)
        | Amount::Party(_) => {
            unreachable!("the card table refuses an amount the layers cannot read")
        }
    })
}

/// The N of each bushido ability of `member`, added up (see CR 702.45a), with the abilities
/// layer 6 left it. Bushido X counts its amount now.
#[cold]
#[inline(never)]
fn bushido_points<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    by: Reader,
    member: Option<L::Slot>,
) -> Result<usize, Full> {
    let slot = read_member(member);
    let at =
        (s.battlefield_position(slot)).expect("a layer changes a permanent on the battlefield");
    let mut fixed = 0;
    let mut counted: Vec<&'static Amount> = Vec::new();
    s.row_abilities(t, slot, &s.rows()[at], &mut |ability| {
        if let Some(n) = ability.bushido_n() {
            fixed += usize::from(n);
        } else if let Some(amount) = ability.bushido_x_amount() {
            counted.push(amount);
        }
    });
    counted.into_iter().try_fold(fixed, |sum, amount| {
        sum.checked_add(defined(s, t, amount, by, member)?)
            .ok_or(Full::here())
    })
}

/// How many counters of `kind` the `players` have in all (see CR 122.1), out of line: few games
/// read them.
#[cold]
#[inline(never)]
fn count_player_counters<L: Layout>(
    s: &Rederive<'_, L>,
    players: PlayerSet,
    kind: CounterKind,
) -> usize {
    use vellum_kernel::Number as _;
    (players.in_seat_order())
        .map(|player| usize::try_from(s.player_counters_of(player, kind).to_i64()).unwrap_or(0))
        .fold(0, usize::saturating_add)
}

/// The controller, as layer 2 left it, of the permanent the ability's source is attached to, or
/// `None` if it is attached to nothing on the battlefield.
fn hosts_controller<L: Layout>(s: &Rederive<'_, L>, by: Reader) -> Option<Seat> {
    (by.at)
        .and_then(|at| s.object(s.battlefield()[at]).attached_to())
        .and_then(|host| s.battlefield_position(host))
        .map(|host_at| s.rows()[host_at].controller)
}

/// Resolves [`GraveyardScope::AttachedController`] to that player's own graveyard
/// ([`hosts_controller`]), and [`GraveyardScope::Chosen`] to the chosen player's.
pub(super) fn graveyard_scope<L: Layout>(
    s: &Rederive<'_, L>,
    scope: GraveyardScope,
    by: Reader,
) -> (GraveyardScope, Option<Seat>) {
    match scope {
        GraveyardScope::AttachedController => (GraveyardScope::Controller, hosts_controller(s, by)),
        GraveyardScope::Chosen => (
            GraveyardScope::Controller,
            super::filtering::chosen_by(s, by),
        ),
        GraveyardScope::All | GraveyardScope::Controller | GraveyardScope::Opponents => {
            (scope, Some(by.you))
        }
    }
}

/// The `amount` that a characteristic-defining ability of a card off the battlefield reads, as the
/// layers so far have left the permanents: for `you`, the card's owner. A card in a shared
/// graveyard has no owner, so each count that depends on "you" is 0 there and the rest is anyone's
/// to read.
fn of_card<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (card, amount): (L::Slot, &Amount),
    you: Option<Seat>,
    words: &vellum_card::Words,
) -> Result<usize, Full> {
    // A number added to such a count still counts.
    if you.is_none() {
        let of = |amount| of_card(s, t, (card, amount), you, words);
        if let Amount::Plus(n, amount) = *amount {
            return Ok(of(amount)?.saturating_add(n.into()));
        } else if let Amount::Sum(a, b) = *amount {
            return Ok(of(a)?.saturating_add(of(b)?));
        } else if let Amount::Times(n, amount) = *amount {
            return Ok(of(amount)?.saturating_mul(n.into()));
        } else if let Amount::AtMost(most, amount) = *amount {
            return Ok(of(amount)?.min(most.into()));
        }
    }
    let mut names_you = false;
    amount.walk(&mut |node| {
        names_you |= matches!(
            node,
            vellum_card::Node::Players(
                vellum_card::Players::You | vellum_card::Players::EachOpponent
            )
        );
    });
    if you.is_none() && names_you {
        return Ok(0);
    }
    let owner = Reader {
        you: you.unwrap_or(Seat::P0),
        words: *words,
        at: None,
        emblem: None,
    };
    defined(s, t, amount, owner, Some(card))
}

/// The total power or toughness of `cards` exiled with `source`, each as the layers so far have left
/// what its own ability counts.
#[cold]
#[inline(never)]
fn exiled_total<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    source: ObjectRef<L>,
    cards: (ExiledCards, PtStat),
) -> Result<usize, Full> {
    signed_exiled_total(s, t, source, cards).map(|total| usize::try_from(total).unwrap_or(0))
}

/// The power or toughness of cards exiled with the source if `amount` is that and may be below zero
/// (see [CR 107.1b]): "If a calculation that would determine the result of an effect yields a
/// negative number, zero is used instead, unless that effect doubles, triples, or sets to a specific
/// value a player's life total or the power and/or toughness of a creature or creature card." So the
/// total of several cards is below zero only where it `sets` a power or toughness, as Wretched
/// Bonemass's does. The number of "the last creature card exiled with it" is that one card's own.
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
pub(super) fn signed_of_exiled<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    amount: &Amount,
    by: Reader,
    member: Option<L::Slot>,
    sets: bool,
) -> Result<Option<i64>, Full> {
    let (objects, stat) = if let Amount::Power(objects) = amount {
        (objects, PtStat::Power)
    } else if let Amount::Toughness(objects) = amount {
        (objects, PtStat::Toughness)
    } else {
        return Ok(None);
    };
    let Some(cards) = ExiledCards::of(objects) else {
        return Ok(None);
    };
    if !sets && cards != ExiledCards::LastCreature {
        return Ok(None);
    }
    signed_exiled_total(s, t, exiling(s, by, member), (cards, stat)).map(Some)
}

/// [`exiled_total`] where the number can be below zero.
fn signed_exiled_total<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    source: ObjectRef<L>,
    cards: (ExiledCards, PtStat),
) -> Result<i64, Full> {
    let full = std::cell::Cell::new(None);
    let total = s.signed_exiled_total(t, source, cards, &|card, amount, you, words| {
        of_card(s, t, (card, amount), you, words).unwrap_or_else(|error| {
            full.set(Some(error));
            0
        })
    });
    full.get().map_or(Ok(total), Err)
}

/// The object whose exiled cards an amount reads: the permanent whose ability `by` reads, or the
/// card in exile, `member`, whose own ability defines a power that is being totaled.
fn exiling<L: Layout>(s: &Rederive<'_, L>, by: Reader, member: Option<L::Slot>) -> ObjectRef<L> {
    let slot = by.at.map(|at| s.battlefield()[at]).or(member);
    s.object_ref(slot.expect("the card table refuses an emblem that defines a power"))
}

/// The permanent an amount that reads each permanent its part changes is read of
/// ([`static_ability::reads_each`]).
pub(super) fn read_member<Slot>(member: Option<Slot>) -> Slot {
    member.expect("a part that reads each permanent is read for each")
}
