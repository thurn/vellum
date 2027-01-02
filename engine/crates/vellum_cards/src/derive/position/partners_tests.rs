use super::*;
use crate::props;
use vellum_card::words::Words;
use vellum_card::{Node, Players, StatValue, Subtype};

#[test]
fn chooses_a_tapped_creature_within_the_bound_and_an_untapped_contrast() {
    let def = CARDS.get(crate::names::PORTABLE_HOLE).unwrap();
    let filter = Filter::All(
        &const {
            [
                Filter::Types(Types::CREATURE),
                vellum_card::prelude::mana_value_at_most(2),
                Filter::Tapped,
                Filter::Whose(&Players::EachOpponent),
            ]
        },
    );
    assert_eq!(sides(filter).collect::<Vec<_>>(), [P1]);
    let [matching, contrasting] = pair(def, &[], filter, P1, true, &|_| false);
    let matching = matching.unwrap();
    assert_eq!(matching.card, props::VANILLA.card);
    assert!(matching.tapped);
    assert_eq!(contrasting.unwrap().card, props::FLIER.card);
    assert!(!contrasting.unwrap().tapped);
}

/// Whether `parts` ask for a Vehicle or Spacecraft that is a creature. Crewing, a station
/// ability, or another effect makes these artifacts creatures during play.
fn becomes_a_creature_in_play(parts: &[Filter]) -> bool {
    let creature = parts
        .iter()
        .any(|part| matches!(part, Filter::Types(types) if *types == Types::CREATURE));
    creature
        && parts.iter().any(|part| {
            matches!(part, Filter::SubtypeWord(word)
                if matches!(word.read(&Words::NONE), Subtype::Vehicle | Subtype::Spacecraft))
        })
}

/// Whether `matches` with `printed` can evaluate `filter` to `Some(true)` and `Some(false)`
/// on a starting battlefield permanent. Exhaustive over `Filter` and `Players` so a new
/// runtime, attachment or chosen-value predicate cannot silently drift out of sync with
/// `printed`.
fn printed_outcomes(filter: Filter) -> (bool, bool) {
    match filter {
        Filter::Any | Filter::Unpaired | Filter::OwnedByController | Filter::RepresentedByCard => {
            (true, false)
        }
        Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Tapped
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::Stat {
            value: StatValue::Number(_) | StatValue::Odd | StatValue::Even,
            ..
        }
        | Filter::ManaCostIs(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasCycling
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasFreerunning
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Keywords(_) => (true, true),
        Filter::InZone(zone) => (zone == Zone::Battlefield, zone != Zone::Battlefield),
        Filter::Whose(players) | Filter::Owned(players) => match *players {
            Players::EachPlayer => (true, false),
            Players::You | Players::EachOpponent | Players::YouAnd(Players::EachTeammate) => {
                (true, true)
            }
            Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::EachOther(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
            | Players::Target(_)
            | Players::YouAndTarget(_) => (false, false),
        },
        Filter::Token
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasFlashback
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasUnearth
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByAnother
        | Filter::EnchantedByYou
        | Filter::Targets { .. }
        | Filter::SharesColorWithThis
        | Filter::Commander => (false, true),
        Filter::Stat { .. }
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        // A position notes no names, so whether a partner has one is unknown.
        | Filter::NameNotedInDraft(_)
        | Filter::ChosenNumberIs(_) => (false, false),
        Filter::Not(part) => {
            let (t, f) = printed_outcomes(*part);
            (f, t)
        }
        Filter::All(parts) => (
            !becomes_a_creature_in_play(parts)
                && parts.iter().all(|&part| printed_outcomes(part).0),
            parts.iter().any(|&part| printed_outcomes(part).1),
        ),
        Filter::AnyOf(parts) => (
            parts.iter().any(|&part| printed_outcomes(part).0),
            parts.iter().all(|&part| printed_outcomes(part).1),
        ),
    }
}

/// An Aura cannot start unattached. Check the actual battlefield after the
/// preparatory spells resolve, before the card under test is played.
fn attached_partner(def: &'static CardDef, filter: Filter, seat: Seat) -> bool {
    use vellum_scenario::{Action, Assertion, Live};

    crate::derive::of_card(def).iter().any(|scenario| {
        let mut live = Live::new(&CARDS, scenario).unwrap();
        for &action in scenario.actions {
            if matches!(action, Action::Cast { card, .. } | Action::Activate { card, .. } if card == def.name) {
                return live.snapshot().unwrap().iter().any(|fact| {
                    let Assertion::PermanentState { object, state } = fact else {
                        return false;
                    };
                    let Some(name) = object.name else {
                        return false;
                    };
                    object.player == seat && state.attached_to.is_some() && matches(filter, seat, &|part| {
                        printed(part, Permanent::new(name), CARDS.get(name).unwrap().front(), Zone::Battlefield)
                    }) == Some(true)
                });
            }
            live.act(action).unwrap();
        }
        false
    })
}

/// The ordinary pool excludes the source by name. An ability that counts its own name can
/// instead start with a tapped copy beside the untapped source, or beside the source in hand.
fn copy_partner(def: &'static CardDef, filter: Filter, seat: Seat) -> bool {
    crate::derive::of_card(def).iter().any(|scenario| {
        let board = scenario.setup.players[seat.index()].permanents;
        (board.iter().any(|p| p.card == def.name && !p.tapped)
            || scenario.setup.players[0].hand.contains(&def.name))
            && board.iter().any(|&p| {
                p.card == def.name
                    && p.tapped
                    && matches(filter, seat, &|part| {
                        printed(part, p, def.face(p.face), Zone::Battlefield)
                    }) == Some(true)
            })
    })
}

#[test]
fn printed_battlefield_filters_have_a_partner_in_the_pool() {
    use crate::derive::witness::requires_aura_on;
    use vellum_card::{Objects, TargetKind};

    let mut missing = Vec::new();
    for &def in CARDS.cards() {
        let mut check = |filter: Filter| {
            // Skip filters that `matches` with `printed` can never evaluate to `Some(true)`
            // on a starting board permanent (for example combat states, designations,
            // modifications, or values chosen as a permanent enters).
            if !printed_outcomes(filter).0 || forbids_own_name(def, filter) {
                return;
            }
            for seat in sides(filter) {
                if matches(filter, seat, &|_| None) == Some(false)
                    || !printed_possible_on(filter, seat)
                {
                    continue;
                }
                let wanted = Wanted {
                    meets: Some(filter),
                    misses: None,
                    types: None,
                    seat,
                    zone: Zone::Battlefield,
                };
                let partner = pick_wanted(def, &|_| false, true, wanted);
                let has_partner = partner.is_some()
                    || (requires_aura_on(filter, seat) && attached_partner(def, filter, seat))
                    || copy_partner(def, filter, seat)
                    || host_or_token_name(filter);
                if !has_partner {
                    missing.push(format!(
                        "{} needs a board prop for {filter:?} on seat {seat}",
                        def.name
                    ));
                }
            }
        };
        def.walk(&mut |node| {
            if let Node::Objects(
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }
                | Objects::InZoneOf {
                    zone: Zone::Battlefield,
                    filter,
                    ..
                },
            ) = node
            {
                check(*filter);
            }
        });
        for target in def.faces.iter().flat_map(|face| {
            face.abilities
                .iter()
                .chain(face.grants)
                .flat_map(vellum_card::Ability::targets)
        }) {
            if matches!(
                target.kind,
                TargetKind::Permanent
                    | TargetKind::PermanentOrPlayer
                    | TargetKind::SpellOrPermanent
            ) {
                check(target.filter);
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

/// Whether `filter` can evaluate to `Some(true)` by what a starting permanent on `seat`
/// prints: like `printed_outcomes(filter).0`, except an `AnyOf` alternative that `seat`
/// rules out (such as an enchantment you control, for an opponent) does not count.
fn printed_possible_on(filter: Filter, seat: Seat) -> bool {
    match filter {
        Filter::AnyOf(parts) => parts.iter().copied().any(|part| {
            matches(part, seat, &|_| None) != Some(false) && printed_possible_on(part, seat)
        }),
        Filter::All(parts) => {
            !becomes_a_creature_in_play(parts)
                && parts.iter().all(|&part| printed_possible_on(part, seat))
        }
        other => printed_outcomes(other).0,
    }
}

/// A card that can only be cast while no permanent of its own name is on the battlefield
/// (such as Tidal Influence) cannot have a starting permanent that meets that filter.
fn forbids_own_name(def: &CardDef, filter: Filter) -> bool {
    use vellum_card::{Amount, Comparison, Condition, Objects};
    matches!(filter, Filter::Named(name) if name == def.name)
        && matches!(
            def.front().cast_condition,
            Some(Condition::Not(Condition::Compare(
                Amount::Count(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Named(name),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))) if *name == def.name
        )
}

/// A name that no card has, such as a token's or one that an effect gives ("becomes a
/// creature named Fenric"), so no card can start on the board for it. So too "equipped
/// creature or a creature you control named" such a name, whose other alternative is the
/// creature this Equipment is attached to, which starting objects are not.
fn host_or_token_name(filter: Filter) -> bool {
    let unprinted = |part: &Filter| {
        matches!(*part, Filter::All(all)
        if all.iter().any(|&p| matches!(p, Filter::Named(name) if CARDS.get(name).is_none())))
    };
    let Filter::AnyOf(parts) = filter else {
        return unprinted(&filter);
    };
    let host = Filter::OneOf(&vellum_card::Objects::AttachedTo);
    parts.contains(&host) && parts.iter().all(|part| *part == host || unprinted(part))
}

/// An artifact enchantment meets both alternatives of "artifact or enchantment", so it
/// tells neither apart. Beside an artifact that is no enchantment, the other alternative
/// gets an enchantment that is no artifact and no creature.
#[test]
fn each_alternative_of_a_target_filter_gets_a_partner_of_its_own() {
    let def = CARDS.get(crate::names::REVOKE_EXISTENCE).unwrap();
    let mut battlefield = [Vec::new(), vec![Permanent::new(props::ARTIFACT.card)]];
    let mut graveyards = [Vec::new(), Vec::new()];
    assert!(add_exclusive(def, &mut battlefield, &mut graveyards, false));
    let added: Vec<Types> = battlefield
        .iter()
        .flatten()
        .filter(|p| p.card != props::ARTIFACT.card)
        .map(|p| CARDS.get(p.card).unwrap().front().types)
        .collect();
    assert_eq!(added.len(), 1, "{battlefield:?}");
    assert!(
        added[0].contains(Types::ENCHANTMENT)
            && !added[0].contains(Types::ARTIFACT)
            && !added[0].contains(Types::CREATURE)
    );
    assert!(!add_exclusive(
        def,
        &mut battlefield,
        &mut graveyards,
        false
    ));
}

/// "Historic" is three qualities (CR 700.6), and each gets an object that has it and neither of
/// the others, so that a filter that lost one of them refuses that object.
#[test]
fn each_part_of_historic_gets_a_card_of_its_own() {
    let def = CARDS.get(crate::names::REVOKE_EXISTENCE).unwrap();
    let alone: Vec<Filter> = exclusive_subjects(Filter::Historic).collect();
    assert_eq!(alone.len(), Filter::HISTORIC_PARTS.len());
    for (part, only) in Filter::HISTORIC_PARTS.into_iter().zip(alone) {
        let found = library_matches(def, only, 1);
        let card = CARDS
            .get(found.first().expect("a card with one part"))
            .unwrap();
        for other in Filter::HISTORIC_PARTS {
            let has = printed(
                other,
                Permanent::new(card.name),
                card.front(),
                Zone::Library,
            );
            assert_eq!(has, Some(other == part), "{} and {other:?}", card.name);
        }
    }
}

#[test]
fn an_unqualified_creature_type_gets_a_partner_on_both_sides() {
    let def = CARDS.get(crate::names::LORD_OF_ATLANTIS).unwrap();
    let mut battlefield = [
        vec![Permanent::new(props::VANILLA.card)],
        vec![Permanent::new(props::FLIER.card)],
    ];
    assert!(add(def, &mut battlefield, false));
    let [mine, theirs] = battlefield;
    assert_eq!(mine[1].card, props::THIEF.card);
    assert_ne!(theirs[1].card, mine[1].card);
    let merfolk = Filter::Subtype(Subtype::Merfolk);
    for permanent in [mine[1], theirs[1]] {
        let face = CARDS.get(permanent.card).unwrap().front();
        assert_eq!(
            printed(merfolk, permanent, face, Zone::Battlefield),
            Some(true)
        );
    }
}

/// A creature returned to pay for web-slinging shares its name with no permanent of the
/// opponent's, so a spell that targets either player's creature has a target to name.
#[test]
fn creatures_returned_as_a_cost_have_names_of_their_own() {
    use vellum_card::{CardDef, CastingOption, CostKeyword, Face, card, mana};

    static SLINGER: CardDef = card(
        "Test Slinger",
        &[Face::EMPTY.casting(&[CastingOption::keyed(CostKeyword::WebSlinging, mana("{U}"))])],
    );
    let mut board = Vec::new();
    add_return_costs(&SLINGER, &mut board);
    assert_eq!(board.len(), 2, "two payments to choose between");
    for returned in board {
        assert!(returned.tapped, "web-slinging returns a tapped creature");
        let shared = super::super::OPPONENT_PERMANENTS
            .iter()
            .any(|theirs| theirs.card == returned.card);
        assert!(!shared, "the opponent also has {}", returned.card);
    }
}
