use vellum_card::CastNumber;
use vellum_card::{Duration, Objects, TurnStep, Types};

use super::*;

const B: ZoneSet = ZoneSet::BATTLEFIELD;

#[test]
fn a_trigger_listens_to_the_kind_of_its_event() {
    let creature = Filter::Types(Types::CREATURE);
    for (trigger, kind) in [
        (Trigger::ENTERS, EventKind::Enters),
        (
            Trigger::of(TriggerEvent::Enters, Subject::A(creature)),
            EventKind::Enters,
        ),
        (Trigger::DIES, EventKind::Dies),
        (
            Trigger::of(TriggerEvent::Dies, Subject::A(creature)),
            EventKind::Dies,
        ),
        (
            Trigger::of(TriggerEvent::Leaves, Subject::This),
            EventKind::Leaves,
        ),
        (Trigger::ATTACKS, EventKind::Attack),
        (Trigger::attack(Players::EachOpponent), EventKind::Attack),
        (Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER, EventKind::Damage),
        (
            Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent),
            EventKind::Damage,
        ),
        (
            Trigger::step(TurnStep::Upkeep, Players::EachPlayer),
            EventKind::Step,
        ),
        (Trigger::main_phase(Players::You), EventKind::Step),
        (
            Trigger::creates_tokens(Players::You, creature),
            EventKind::Tokens,
        ),
        (
            Trigger::casts(Players::EachOpponent, creature),
            EventKind::Cast,
        ),
        (Trigger::discards(Players::You), EventKind::Discard),
        (Trigger::draws(Players::EachPlayer), EventKind::Draw),
        (
            Trigger::state(&vellum_card::Condition::WonFlip),
            EventKind::State,
        ),
    ] {
        assert_eq!(listens_to(&trigger, B), Ok(Some(kind)), "{trigger:?}");
    }
}

/// A delayed trigger is in no index: it waits in the state for its step.
#[test]
fn a_delayed_trigger_waits_for_a_step_and_listens_to_nothing() {
    let end = Trigger::step(TurnStep::End, Players::EachPlayer).next();
    assert_eq!(listens_to(&end, B), Ok(None));
    assert_eq!(
        listens_to(&Trigger::main_phase(Players::You).next(), B),
        Ok(None)
    );
    // Another event is offered to the delayed-trigger store as it happens, so long as the
    // trigger names no source permanent, which a delayed ability has none of.
    assert_eq!(
        listens_to(&Trigger::draws(Players::You).next(), B),
        Ok(None)
    );
    // "When that player next casts a spell" is about the player the ability carries, whom no
    // permanent's own trigger has.
    let theirs = Trigger::casts(Players::ThatPlayer, Filter::Any);
    assert_eq!(listens_to(&theirs.next(), B), Ok(None));
    let through_their_turn = theirs.until(vellum_card::Duration::EndOfTheirNextTurn);
    assert_eq!(listens_to(&through_their_turn, B), Ok(None));
    assert_eq!(listens_to(&theirs, B), Err(Unmatched::Whose));
    assert_eq!(
        listens_to(&Trigger::ENTERS.next(), B),
        Err(Unmatched::Delayed)
    );
}

#[test]
fn a_delayed_trigger_with_a_duration_waits_for_its_event_in_the_state() {
    let attacks = Trigger::of(
        TriggerEvent::Attacks,
        Subject::AttackingYouOrYourPlaneswalkers,
    );
    let until = attacks.until(vellum_card::Duration::UntilYourNextTurn);
    assert_eq!(listens_to(&until, B), Ok(None));
    let creature = Subject::A(Filter::Types(Types::CREATURE));
    assert_eq!(
        listens_to(
            &Trigger::of(TriggerEvent::Attacks, creature).until(vellum_card::Duration::EndOfTurn),
            B
        ),
        Ok(None)
    );
    // "Whenever a creature dies this turn" waits for each death; without a duration, which of
    // several simultaneous deaths fires it would be a choice.
    let dies = Trigger::of(TriggerEvent::Dies, creature);
    assert_eq!(
        listens_to(&dies.until(vellum_card::Duration::EndOfTurn), B),
        Ok(None)
    );
    assert_eq!(listens_to(&dies.next(), B), Err(Unmatched::Delayed));
    // So does "whenever another creature dies this turn", but not "the next time another creature
    // dies", nor "whenever one or more other creatures die this turn".
    let end = vellum_card::Duration::EndOfTurn;
    let another = Trigger::of(
        TriggerEvent::Dies,
        Subject::Another(Filter::Types(Types::CREATURE)),
    );
    assert_eq!(listens_to(&another.until(end), B), Ok(None));
    assert_eq!(listens_to(&another.next(), B), Err(Unmatched::Delayed));
    assert_eq!(
        listens_to(&another.batched().until(end), B),
        Err(Unmatched::Delayed)
    );
    // "Whenever you gain life this turn" waits for each life gain event.
    let until = vellum_card::Duration::EndOfTurn;
    assert_eq!(
        listens_to(&Trigger::YOU_GAIN_LIFE.until(until), B),
        Ok(None)
    );
    // "Until your next turn, whenever a creature becomes tapped" waits for each tap. "One or more"
    // are matched together, which the store does not do.
    let taps = Trigger::becomes_tapped(creature);
    assert_eq!(listens_to(&taps.until(until), B), Ok(None));
    assert_eq!(
        listens_to(&taps.batched().until(until), B),
        Err(Unmatched::Delayed)
    );
    // Nothing compares the permanent tapped with one the ability carries, so that is refused.
    let carried = Trigger::becomes_tapped(Subject::Carried(Filter::Any));
    assert_eq!(
        listens_to(&carried.until(until), B),
        Err(Unmatched::Subject)
    );
    // So does "whenever a card is put into an opponent's graveyard from anywhere this turn" for
    // each card. "One or more cards" are matched together, which the store does not do.
    let buried = Trigger::put_into_graveyard_from(ZoneSet::ALL, Subject::A(Filter::Any))
        .whose(Players::EachOpponent);
    assert_eq!(listens_to(&buried.until(until), B), Ok(None));
    assert_eq!(listens_to(&buried.next(), B), Err(Unmatched::Delayed));
    assert_eq!(
        listens_to(&buried.batched().until(until), B),
        Err(Unmatched::Delayed)
    );
    // "Whenever a spell or ability an opponent controls causes you to discard cards this turn"
    // waits for all the cards discarded together. Without a duration it is not one the store takes.
    let discarded = Trigger::of(TriggerEvent::DiscardedByOpponent, Subject::A(Filter::Any))
        .whose(Players::You)
        .batched();
    assert_eq!(listens_to(&discarded.until(until), B), Ok(None));
    assert_eq!(listens_to(&discarded.next(), B), Err(Unmatched::Delayed));
    assert_eq!(listens_to(&discarded, B), Ok(Some(EventKind::DiscardBatch)));
    // A permanent's ability is matched on its own attacks only.
    assert_eq!(listens_to(&attacks, B), Err(Unmatched::Subject));
    // "At the beginning of each combat this turn" waits on after each step that fires it. The
    // first such step of a turn is not told apart from the others in the store.
    let combat = Trigger::step(TurnStep::BeginningOfCombat, Players::EachPlayer);
    assert_eq!(
        listens_to(&combat.until(vellum_card::Duration::EndOfTurn), B),
        Ok(None)
    );
    let first = Trigger::first_step(TurnStep::Upkeep, Players::EachPlayer);
    assert_eq!(
        listens_to(&first.until(vellum_card::Duration::EndOfTurn), B),
        Err(Unmatched::Delayed)
    );
}

#[test]
fn a_death_or_exile_is_a_departure() {
    let creature = Filter::Types(Types::CREATURE);
    for subject in [
        Subject::This,
        Subject::AttachedTo,
        Subject::Another(creature),
    ] {
        let printed = Trigger::of(TriggerEvent::DiesOrExiled, subject);
        assert_eq!(listens_to(&printed, B), Ok(Some(EventKind::Leaves)));
    }
    // A delayed one waits for the object it carries, and for no source of its own.
    let carried = Trigger::of(TriggerEvent::DiesOrExiled, Subject::Carried(creature)).next();
    assert_eq!(listens_to(&carried, B), Ok(None));
    let own = Trigger::of(TriggerEvent::DiesOrExiled, Subject::This).next();
    assert_eq!(listens_to(&own, B), Err(Unmatched::Delayed));
}

#[test]
fn a_block_of_a_named_creature_is_read_of_each_pair() {
    const FLIER: &Filter = &Filter::Keywords(vellum_card::Keywords::FLYING);
    assert_eq!(listens_to(&Trigger::BLOCKS, B), Ok(Some(EventKind::Block)));
    assert_eq!(
        listens_to(&Trigger::blocks_a(FLIER), B),
        Ok(Some(EventKind::Blocked))
    );
}

/// "Whenever a creature blocks", printed on a permanent, and "whenever a creature blocks this
/// turn", which a resolving spell leaves waiting in the state.
#[test]
fn a_block_by_any_creature_is_read_of_each_blocker() {
    let blocks = Trigger::of(
        TriggerEvent::Blocks { what: None },
        Subject::A(Filter::Types(Types::CREATURE)),
    );
    assert_eq!(listens_to(&blocks, B), Ok(Some(EventKind::Block)));
    let this_turn = blocks.until(Duration::EndOfTurn);
    assert_eq!(listens_to(&this_turn, B), Ok(None));
}

#[test]
fn your_next_turn_is_waited_for_by_a_delayed_ability_only() {
    let next = Trigger::your_next_turn_step(TurnStep::End);
    assert_eq!(listens_to(&next, B), Ok(None));
    let printed = Trigger {
        delayed: false,
        ..next
    };
    assert_eq!(listens_to(&printed, B), Err(Unmatched::Delayed));
}

#[test]
fn a_subject_the_engine_does_not_match_is_refused() {
    let creature = Subject::A(Filter::Types(Types::CREATURE));
    for trigger in [
        // Another object becoming monstrous.
        Trigger::of(TriggerEvent::BecomesMonstrous, creature),
        // The object itself where the event is matched by a filter.
        Trigger::of(TriggerEvent::Casts, Subject::This),
        Trigger::of(TriggerEvent::Discards, Subject::This),
        Trigger::of(TriggerEvent::CreatesTokens, Subject::This),
        Trigger::of(
            TriggerEvent::PlayerAttacks(vellum_card::Declared::ANY),
            Subject::This,
        ),
        // A subject where the event is about no object.
        Trigger::of(TriggerEvent::Step(TurnStep::Upkeep), creature),
        Trigger::of(TriggerEvent::MainPhase, Subject::This),
        Trigger::of(TriggerEvent::Draws(vellum_card::Draws::Each), creature),
    ] {
        assert_eq!(
            listens_to(&trigger, B),
            Err(Unmatched::Subject),
            "{trigger:?}"
        );
    }
}

/// "Whenever a creature you control attacks" is matched against each attacker declared.
#[test]
fn a_filtered_creature_attacking_is_matched() {
    let trigger = Trigger::of(
        TriggerEvent::Attacks,
        Subject::A(Filter::Types(Types::CREATURE)),
    );
    assert_eq!(listens_to(&trigger, B), Ok(Some(EventKind::Attack)));
}

/// "Whenever a creature blocks" is matched against each blocker declared, for a permanent and for
/// a delayed ability alike.
#[test]
fn a_filtered_creature_blocking_is_matched() {
    let creature = Subject::A(Filter::Types(Types::CREATURE));
    let blocks = Trigger::of(TriggerEvent::Blocks { what: None }, creature);
    assert_eq!(listens_to(&blocks, B), Ok(Some(EventKind::Block)));
    let this_turn = blocks.until(vellum_card::Duration::EndOfTurn);
    assert_eq!(listens_to(&this_turn, B), Ok(None));
}

/// "A permanent entering causes a triggered ability to trigger" says nothing of which permanent.
#[test]
fn an_entry_that_causes_a_trigger_names_no_permanent() {
    let caused = Trigger::ENTERING_CAUSES_A_TRIGGER;
    assert_eq!(listens_to(&caused, B), Ok(Some(EventKind::Enters)));
    let by_a_creature = Trigger {
        subject: Subject::A(Filter::Types(Types::CREATURE)),
        ..caused
    };
    assert_eq!(listens_to(&by_a_creature, B), Err(Unmatched::Subject));
}

/// "Whenever a creature you control deals combat damage to a planeswalker" is matched against the
/// source of each damage, whether the trigger asks for
/// combat damage, noncombat damage or either.
#[test]
fn a_filtered_creature_dealing_damage_to_a_permanent_is_matched() {
    let to_a_planeswalker = |dealing| {
        Trigger::deals_damage(
            Subject::A(Filter::Types(Types::CREATURE)),
            dealing,
            vellum_card::DealtTo::Permanent(&const { Filter::Types(Types::PLANESWALKER) }),
        )
    };
    for dealing in [
        vellum_card::Dealing::Combat,
        vellum_card::Dealing::Noncombat,
        vellum_card::Dealing::Any,
    ] {
        assert_eq!(
            listens_to(&to_a_planeswalker(dealing), B),
            Ok(Some(EventKind::Damage))
        );
    }
}

/// Combat damage to a player is matched against a filter of the creature that dealt it, as
/// the monarch's "whenever a creature deals combat damage to the monarch" says.
#[test]
fn a_filtered_creature_dealing_combat_damage_is_matched() {
    let trigger = Trigger {
        subject: Subject::A(Filter::Types(Types::CREATURE)),
        ..Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER
    };
    assert_eq!(listens_to(&trigger, B), Ok(Some(EventKind::Damage)));
}

/// "Until end of turn, whenever a creature is dealt damage" waits in the delayed-trigger store, which
/// is offered each creature once. One that counts each source of the damage is refused, unless it is
/// about the permanent that made it: "until your next turn, whenever a creature deals combat damage
/// to [this]".
#[test]
fn a_delayed_ability_may_wait_for_a_creature_to_be_dealt_damage() {
    let creature = Subject::A(Filter::Types(Types::CREATURE));
    let until = vellum_card::Duration::EndOfTurn;
    let dealt = Trigger::is_dealt_damage(creature, false).until(until);
    assert_eq!(listens_to(&dealt, B), Ok(None));
    let by_source = Trigger {
        event: TriggerEvent::IsDealtDamage {
            to: vellum_card::DamageTaker::PermanentBySource,
            dealing: vellum_card::Dealing::Any,
        },
        ..dealt
    };
    assert_eq!(listens_to(&by_source, B), Err(Unmatched::Delayed));
    let to_this = Trigger::is_dealt_damage_by_each_source(Subject::This, true);
    assert_eq!(listens_to(&to_this.until(until), B), Ok(None));
    assert_eq!(listens_to(&to_this.next(), B), Err(Unmatched::Delayed));
    let once_for_all = Trigger::is_dealt_damage(Subject::This, true).until(until);
    assert_eq!(listens_to(&once_for_all, B), Err(Unmatched::Delayed));
}

/// "Until your next turn, whenever either of those creatures deals combat damage" waits for what each
/// source dealt in all. It must carry the creatures it watches and last for a stated time.
#[test]
fn a_delayed_ability_may_wait_for_all_the_damage_a_carried_creature_deals() {
    let combat = vellum_card::Dealing::Combat;
    let until = vellum_card::Duration::UntilYourNextTurn;
    let carried = Trigger::deals_in_all(Subject::Carried(Filter::Any), combat);
    assert_eq!(listens_to(&carried.until(until), B), Ok(None));
    assert!(listens_to(&carried.next(), B).is_err());
    let any = Trigger::deals_in_all(Subject::A(Filter::Any), combat);
    assert_eq!(listens_to(&any.until(until), B), Err(Unmatched::Delayed));
}

#[test]
fn players_the_engine_does_not_match_are_refused() {
    for trigger in [
        // An event no player does.
        Trigger::ENTERS.whose(Players::You),
        Trigger::DIES.whose(Players::EachOpponent),
        Trigger::ATTACKS.whose(Players::ThatPlayer),
        // Players a trigger event cannot be read for.
        Trigger::casts(Players::ThatPlayer, Filter::Any),
        Trigger::draws(Players::ControllerOf(Objects::This)),
        Trigger::step(TurnStep::Upkeep, Players::OwnerOf(Objects::This)),
        Trigger::step(TurnStep::Upkeep, Players::OwnerOf(Objects::AttachedTo)),
        Trigger::step(TurnStep::Upkeep, Players::ControllerOf(Objects::AttachedTo)).next(),
        Trigger::draws(Players::ControllerOf(Objects::AttachedTo)),
    ] {
        assert_eq!(
            listens_to(&trigger, B),
            Err(Unmatched::Whose),
            "{trigger:?}"
        );
    }
}

/// A spell's own cast is matched only where its ability works on the stack, and nothing
/// is matched in a hidden zone.
#[test]
fn where_an_ability_works_decides_what_is_matched() {
    let cast_this = Trigger::of(TriggerEvent::Casts, Subject::This);
    assert_eq!(listens_to(&cast_this, B), Err(Unmatched::Subject));
    assert_eq!(
        listens_to(&cast_this, ZoneSet::STACK),
        Ok(Some(EventKind::Cast))
    );
    let draws = Trigger::draws(Players::You);
    assert_eq!(
        listens_to(&draws, ZoneSet::GRAVEYARD),
        Ok(Some(EventKind::Draw))
    );
    assert_eq!(listens_to(&draws, ZoneSet::ALL), Err(Unmatched::Zone));
}

/// "Your first Human creature spell each turn" counts the spells its filter accepts, so it
/// needs a filter and a number.
#[test]
fn a_cast_numbered_by_its_filter_needs_one() {
    let creature = Filter::Types(Types::CREATURE);
    for number in [CastNumber::ByCasterMatching, CastNumber::InTurnMatching] {
        let first = |n| Trigger::casts(Players::You, creature).numbered(number(n));
        assert_eq!(listens_to(&first(1), B), Ok(Some(EventKind::Cast)));
        assert_eq!(listens_to(&first(0), B), Err(Unmatched::CastNumber));
        let enters = Trigger::ENTERS.numbered(number(1));
        assert_eq!(listens_to(&enters, B), Err(Unmatched::CastNumber));
    }
}

/// "Whenever enchanted player casts a spell other than the first spell they cast each turn or
/// copies a spell" is heard only from the battlefield, where an Aura has a player it enchants.
#[test]
fn an_aura_hears_the_enchanted_players_casts_and_copies() {
    let from = |n| {
        Trigger::casts_or_copies(Players::Enchanted, Filter::Any)
            .numbered(CastNumber::ByCasterAtLeast(n))
    };
    assert_eq!(listens_to(&from(2), B), Ok(Some(EventKind::SpellCopied)));
    assert_eq!(listens_to(&from(0), B), Err(Unmatched::CastNumber));
    // Only the matcher of a cast compares a spell with the name its source chose.
    let named = Filter::Chosen(vellum_card::ChosenKind::CardName);
    assert_eq!(
        listens_to(&Trigger::casts(Players::Enchanted, named), B),
        Ok(Some(EventKind::Cast))
    );
    assert_eq!(
        listens_to(&Trigger::casts_or_copies(Players::Enchanted, named), B),
        Err(Unmatched::Subject)
    );
    let casts = Trigger::casts(Players::Enchanted, Filter::Any);
    assert_eq!(listens_to(&casts, B), Ok(Some(EventKind::Cast)));
    assert_eq!(
        listens_to(&casts, ZoneSet::GRAVEYARD),
        Err(Unmatched::Whose)
    );
}

/// "Whenever enchanted opponent draws a card" is heard only from the battlefield, where an Aura has
/// a player it enchants.
#[test]
fn an_aura_hears_the_enchanted_players_draws() {
    let draws = Trigger::draws(Players::Enchanted);
    assert!(matches!(listens_to(&draws, B), Ok(Some(_))));
    assert_eq!(
        listens_to(&draws, ZoneSet::GRAVEYARD),
        Err(Unmatched::Whose)
    );
}

/// "Whenever a creature enchanted player controls enters" is heard only from the battlefield, one
/// creature at a time, and so is one an opponent controls, whom the ability names as "that player".
/// Any other controller is said by the filter of what enters.
#[test]
fn an_aura_hears_the_enchanted_players_creatures_enter() {
    let creature = Subject::A(Filter::Types(Types::CREATURE));
    let enters = Trigger::of(TriggerEvent::Enters, creature);
    let theirs = enters.whose(Players::Enchanted);
    let opponents = enters.whose(Players::EachOpponent);
    assert_eq!(listens_to(&theirs, B), Ok(Some(EventKind::Enters)));
    assert_eq!(listens_to(&opponents, B), Ok(Some(EventKind::Enters)));
    for refused in [
        listens_to(&theirs, ZoneSet::GRAVEYARD),
        listens_to(&theirs.batched(), B),
        listens_to(&opponents.batched(), B),
        listens_to(&enters.whose(Players::You), B),
    ] {
        assert_eq!(refused, Err(Unmatched::Whose));
    }
}

/// "If that creature entered from a graveyard or you cast it from a graveyard" asks who cast each
/// permanent apart, and no matcher asks it of a group that enters together.
#[test]
fn who_cast_a_permanent_is_matched_for_one_at_a_time() {
    let creature = Subject::A(Filter::Types(Types::CREATURE));
    let event = TriggerEvent::EntersFromOrCastFrom(Zone::Graveyard);
    let yours = Trigger::of(event, creature).whose(Players::You);
    assert_eq!(listens_to(&yours, B), Ok(Some(EventKind::Enters)));
    assert_eq!(listens_to(&yours.batched(), B), Err(Unmatched::Whose));
}

/// "At the beginning of the upkeep of enchanted creature's controller" is heard only from the
/// battlefield, where the source is attached to something.
#[test]
fn an_attached_permanent_hears_the_steps_of_its_hosts_controller() {
    let upkeep = Trigger::step(TurnStep::Upkeep, Players::ControllerOf(Objects::AttachedTo));
    assert_eq!(listens_to(&upkeep, B), Ok(Some(EventKind::Step)));
    assert_eq!(
        listens_to(&upkeep, ZoneSet::GRAVEYARD),
        Err(Unmatched::Whose)
    );
}

/// "At the beginning of the chosen player's upkeep" is heard only from the battlefield, where the
/// permanent remembers the player chosen as it entered.
#[test]
fn a_permanent_hears_the_steps_of_its_chosen_player() {
    let upkeep = Trigger::step(TurnStep::Upkeep, Players::Chosen);
    assert_eq!(listens_to(&upkeep, B), Ok(Some(EventKind::Step)));
    assert_eq!(
        listens_to(&upkeep, ZoneSet::GRAVEYARD),
        Err(Unmatched::Whose)
    );
    assert_eq!(listens_to(&upkeep.next(), B), Err(Unmatched::Whose));
}

/// "Whenever an Aura becomes attached to this creature" names the source alone. A host that is
/// another object, or the source with a further condition, is one the matcher does not read.
#[test]
fn an_attachment_names_its_own_source_as_the_host() {
    const TO_THIS: Filter = Filter::OneOf(&Objects::This);
    let becomes = |to| Trigger::becomes_attached(Subject::A(Filter::Any), to);
    assert_eq!(
        listens_to(&becomes(&TO_THIS), B),
        Ok(Some(EventKind::BecomesAttached))
    );
    for to in [
        &Filter::OneOf(&Objects::AttachedTo),
        &Filter::Not(&TO_THIS),
        &Filter::All(&[Filter::Tapped, TO_THIS]),
    ] {
        assert_eq!(listens_to(&becomes(to), B), Err(Unmatched::Subject));
    }
}

/// "Whenever this creature or enchanted creature attacks" is matched against declared attackers
/// alone, and by no delayed ability: no other matcher finds what the source is attached to.
#[test]
fn this_or_enchanted_creature_is_matched_only_as_it_attacks() {
    let subject = Subject::ThisOr(Filter::OneOf(&Objects::AttachedTo));
    let of = |event| listens_to(&Trigger::of(event, subject), B);
    assert_eq!(of(TriggerEvent::Attacks), Ok(Some(EventKind::Attack)));
    for event in [
        TriggerEvent::AttacksBattle,
        TriggerEvent::AttacksWith(vellum_card::Declared::ALONE),
        TriggerEvent::Dies,
        TriggerEvent::Enters,
    ] {
        assert_eq!(of(event), Err(Unmatched::Subject), "{event:?}");
    }
}

/// "Whenever this creature or a creature it's paired with is dealt damage" is matched against
/// damage to a permanent alone: no other matcher asks which creature the source is paired with.
#[test]
fn this_or_its_partner_is_matched_only_as_it_is_dealt_damage() {
    let of = |event| listens_to(&Trigger::of(event, Subject::THIS_OR_PARTNER), B);
    let damaged = Trigger::is_dealt_damage(Subject::THIS_OR_PARTNER, false);
    assert_eq!(listens_to(&damaged, B), Ok(Some(EventKind::DealtDamage)));
    for event in [
        TriggerEvent::Attacks,
        TriggerEvent::Dies,
        TriggerEvent::Enters,
    ] {
        assert_eq!(of(event), Err(Unmatched::Subject), "{event:?}");
    }
}
