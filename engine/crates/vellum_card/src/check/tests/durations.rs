//! The checks of an effect that lasts while an attachment stays on what it affects, and of a card
//! put onto the battlefield attached to a permanent its controller chooses.

use super::*;
use crate::counter::CounterKind;
use crate::effect::build::{
    change_rule, modify, onto_battlefield, put_onto_attached, replace_until,
};
use crate::prelude::{cards_in, choose_any_number};
use crate::{Modification, Replaced, Replacement, Rewrite, Subject};

const TRIGGER: Trigger = Trigger::becomes_attached(Subject::This, &Filter::Any);

/// Only a change of control or a copy lasts so, and what became attached is named only by an
/// ability that triggers as it does.
#[test]
fn only_control_and_copies_last_while_an_attachment_stays() {
    const WHILE: Duration = Duration::WhileAttachedToIt(&Objects::Carried);
    const CONTROL: Effect = modify(Objects::TriggeredOn, &[Modification::Control], WHILE);
    const LARGER: Effect = modify(Objects::TriggeredOn, &[Modification::ModifyPt(1, 1)], WHILE);
    const OTHER: Effect = modify(
        Objects::TriggeredOn,
        &[Modification::Control],
        Duration::WhileAttachedToIt(&Objects::TriggeredOn),
    );
    const ATTACHED: &[Ability] = &[Ability::triggered(&TRIGGER).effect(&CONTROL)];
    const ENTERS: &[Ability] = &[Ability::triggered(&Trigger::ENTERS).effect(&CONTROL)];
    const PUMPS: &[Ability] = &[Ability::triggered(&TRIGGER).effect(&LARGER)];
    const KEPT_BY_HOST: &[Ability] = &[Ability::triggered(&TRIGGER).effect(&OTHER)];
    assert_eq!(checked(ATTACHED), Ok(()));
    assert_eq!(checked(ENTERS), Err(Malformed::Carried));
    assert_eq!(checked(PUMPS), Err(Malformed::WhileAttachedToIt));
    assert_eq!(checked(KEPT_BY_HOST), Err(Malformed::WhileAttachedToIt));
}

/// The player chooses a host for one card, for each of the cards they chose before, or for each
/// card in a zone matching a filter, and for no other set.
#[test]
fn a_card_or_chosen_cards_enter_attached() {
    const CARD: TargetSpec = TargetSpec::graveyard_card(Filter::Any);
    const ONE: &[Ability] = &[Ability::spell().target(&CARD).effect(&put_onto_attached(
        &onto_battlefield(target()),
        &Filter::Any,
    ))];
    const SET: &[Ability] = &[Ability::spell().effect(&put_onto_attached(
        &onto_battlefield(Objects::ExiledWithThis),
        &Filter::Any,
    ))];
    const AMONG: Objects = cards_in(crate::Zone::Graveyard, &Players::You, Filter::Any);
    const CHOSEN: &[Ability] = &[Ability::spell().effect(&sequence(&[
        choose_any_number(you(), AMONG, crate::Prompt::new(crate::Purpose::Choose)),
        put_onto_attached(&onto_battlefield(Objects::Those), &Filter::Any),
    ]))];
    const ALL: &[Ability] =
        &[Ability::spell().effect(&put_onto_attached(&onto_battlefield(AMONG), &Filter::Any))];
    assert_eq!(checked(ONE), Ok(()));
    assert_eq!(checked(SET), Err(Malformed::PutOntoAttached));
    assert_eq!(checked(CHOSEN), Ok(()));
    assert_eq!(checked(ALL), Ok(()));
}

/// "It's a Treasure artifact with "..."": the ability a permanent enters with is one its face
/// lists, also when it enters attached.
#[test]
fn an_ability_a_permanent_enters_with_is_listed_on_the_face() {
    const CARD: TargetSpec = TargetSpec::graveyard_card(Filter::Any);
    const RETURNED: crate::PutOnto = crate::PutOnto {
        changed: &[
            Modification::SetTypes(crate::Types::ARTIFACT),
            Modification::SetSubtype(crate::Subtype::Treasure),
            Modification::grant(0),
        ],
        ..onto_battlefield(target())
    };
    const LOOSE: &[Ability] = &[Ability::spell()
        .target(&CARD)
        .effect(&Effect::PutOntoBattlefield(&RETURNED))];
    const ATTACHED: &[Ability] = &[Ability::spell()
        .target(&CARD)
        .effect(&put_onto_attached(&RETURNED, &Filter::Any))];
    const GRANTS: &[Ability] = &[Ability::tap_for_mana(crate::ManaSet::any_color(1))];
    let with_grant = |abilities| {
        let face: &'static Face =
            Box::leak(Box::new(Face::EMPTY.abilities(abilities).grants(GRANTS)));
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces: std::slice::from_ref(face),
            tokens: &[],
        }
        .check()
    };
    for abilities in [LOOSE, ATTACHED] {
        assert_eq!(checked(abilities), Err(Malformed::Grant));
        assert_eq!(with_grant(abilities), Ok(()));
    }
}

/// "Until end of turn, if you would put one or more +1/+1 counters on a creature you control, put
/// that many plus one +1/+1 counters on it instead": more counters, by "you" or by anyone, and
/// not on a player. No game asks the order of a lasting multiplier and an addition.
#[test]
fn a_lasting_replacement_of_counters_adds_to_them() {
    const fn more(by: Option<Players>, players: Option<Players>, rewrite: Rewrite) -> Replacement {
        Replacement {
            replaces: Replaced::Counters {
                objects: &Filter::Whose(&Players::You),
                kind: Some(CounterKind::PlusOne),
                only_effects: false,
                by,
                players,
            },
            rewrite,
        }
    }
    const YOU: Option<Players> = Some(Players::You);
    const PLUS: Rewrite = Rewrite::Plus(1);
    const YOURS: &[Ability] =
        &[Ability::spell().effect(&replace_until(&more(YOU, None, PLUS), Duration::EndOfTurn))];
    const ANYONES: &[Ability] =
        &[Ability::spell().effect(&replace_until(&more(None, None, PLUS), Duration::EndOfTurn))];
    const DOUBLED: &[Ability] = &[Ability::spell().effect(&replace_until(
        &more(YOU, None, Rewrite::Multiply(2)),
        Duration::EndOfTurn,
    ))];
    const PLAYERS: &[Ability] =
        &[Ability::spell().effect(&replace_until(&more(YOU, YOU, PLUS), Duration::EndOfTurn))];
    const COMBAT: &[Ability] = &[Ability::spell().effect(&replace_until(
        &more(YOU, None, PLUS),
        Duration::EndOfCombat,
    ))];
    assert_eq!(checked(YOURS), Ok(()));
    assert_eq!(checked(ANYONES), Ok(()));
    assert!(matches!(checked(DOUBLED), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(PLAYERS), Err(Malformed::NotYet(_))));
    assert_eq!(checked(COMBAT), Err(Malformed::WhileSource));
}

/// "Until end of turn, damage that would reduce your life total to less than 1 reduces it to 1
/// instead": a floor for its controller alone.
#[test]
fn a_lasting_floor_on_life_lost_to_damage_is_its_controllers() {
    const fn floor(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::DamageLifeFloor(n),
        }
    }
    const YOURS: &[Ability] =
        &[Ability::spell().effect(&replace_until(&floor(Players::You, 1), Duration::EndOfTurn))];
    const THEIRS: &[Ability] = &[Ability::spell().effect(&replace_until(
        &floor(Players::EachPlayer, 1),
        Duration::EndOfTurn,
    ))];
    const NOTHING: &[Ability] =
        &[Ability::spell().effect(&replace_until(&floor(Players::You, 0), Duration::EndOfTurn))];
    assert_eq!(checked(YOURS), Ok(()));
    assert!(matches!(checked(THEIRS), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(NOTHING), Err(Malformed::NotYet(_))));
}

/// "Until end of turn, if one or more tokens would be created under your control, twice that many
/// of those tokens are created instead": a multiplier of every token, and no addition, which a game
/// would not know to ask the order of.
#[test]
fn a_lasting_replacement_of_tokens_multiplies_them() {
    const TWICE: Replacement = Replacement::tokens_created(Players::You, Rewrite::Multiply(2));
    const MORE: Replacement = Replacement::tokens_created(Players::You, Rewrite::Plus(1));
    const SOME: Replacement = Replacement::multiplies_tokens_of(Types::CREATURE, Players::You, 2);
    const YOURS: &[Ability] =
        &[Ability::spell().effect(&replace_until(&TWICE, Duration::EndOfTurn))];
    const PLUS: &[Ability] = &[Ability::spell().effect(&replace_until(&MORE, Duration::EndOfTurn))];
    const TYPED: &[Ability] =
        &[Ability::spell().effect(&replace_until(&SOME, Duration::EndOfTurn))];
    assert_eq!(checked(YOURS), Ok(()));
    assert!(matches!(checked(PLUS), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(TYPED), Err(Malformed::NotYet(_))));
}

/// "Until your next turn, each creature you control enters with an additional +1/+1 counter on it":
/// a fixed number of counters, on whatever enters, cast or not.
#[test]
fn a_lasting_replacement_gives_counters_to_enter_with() {
    const fn entering(n: &'static Amount, not_cast: bool) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects: &Filter::Whose(&Players::You),
                not_cast,
            },
            rewrite: Rewrite::EntersWithCounters(CounterKind::PlusOne, n),
        }
    }
    const ONE: &[Ability] = &[Ability::spell().effect(&replace_until(
        &entering(&Amount::Fixed(1), false),
        Duration::UntilYourNextTurn,
    ))];
    const NONE: &[Ability] = &[Ability::spell().effect(&replace_until(
        &entering(&Amount::Fixed(0), false),
        Duration::UntilYourNextTurn,
    ))];
    const NOT_CAST: &[Ability] = &[Ability::spell().effect(&replace_until(
        &entering(&Amount::Fixed(1), true),
        Duration::UntilYourNextTurn,
    ))];
    assert_eq!(checked(ONE), Ok(()));
    assert!(matches!(checked(NONE), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(NOT_CAST), Err(Malformed::NotYet(_))));
}

/// "Until end of turn, if a nontoken creature would enter and it wasn't cast, exile it instead": an
/// exile, and no other zone, which could compete with it.
#[test]
fn a_lasting_replacement_exiles_what_would_enter() {
    const CREATURE: Filter = Filter::Types(Types::CREATURE);
    const EXILED: &[Ability] = &[Ability::spell().effect(&replace_until(
        &Replacement::enters_not_cast(&CREATURE, Zone::Exile),
        Duration::EndOfTurn,
    ))];
    const BURIED: &[Ability] = &[Ability::spell().effect(&replace_until(
        &Replacement::enters_not_cast(&CREATURE, Zone::Graveyard),
        Duration::EndOfTurn,
    ))];
    assert_eq!(checked(EXILED), Ok(()));
    assert!(matches!(checked(BURIED), Err(Malformed::NotYet(_))));
}

/// "If a creature an opponent controls would die this turn, exile it instead" is about permanents,
/// which alone have a controller: a filter that forgets to say so would exile a countered spell.
#[test]
fn a_lasting_replacement_asks_who_controls_only_permanents() {
    const CREATURE: Filter = Filter::Types(Types::CREATURE);
    const THEIRS: Filter = Filter::Whose(&Players::EachOpponent);
    const fn dying(objects: &'static Filter) -> Replacement {
        Replacement::put_into(objects, Zone::Graveyard, Zone::Exile)
    }
    const DYING: &[Ability] = &[Ability::spell().effect(&replace_until(
        &dying(&Filter::All(&[
            CREATURE,
            THEIRS,
            Filter::InZone(Zone::Battlefield),
        ])),
        Duration::EndOfTurn,
    ))];
    const ANYWHERE: &[Ability] = &[Ability::spell().effect(&replace_until(
        &dying(&Filter::All(&[CREATURE, THEIRS])),
        Duration::EndOfTurn,
    ))];
    assert_eq!(checked(DYING), Ok(()));
    assert!(matches!(checked(ANYWHERE), Err(Malformed::NotYet(_))));
}

/// "The next time one or more enchantment creatures you control enter this turn, each enters with
/// two additional +1/+1 counters on it": a fixed number of counters, and only this turn.
#[test]
fn a_replacement_of_the_next_entry_gives_fixed_counters_this_turn() {
    const YOURS: Filter = Filter::Whose(&Players::You);
    const fn next(n: &'static Amount) -> Replacement {
        Replacement::next_enter_with_counters(&YOURS, CounterKind::PlusOne, n)
    }
    const TWO: &[Ability] = &[Ability::spell().effect(&replace_until(
        &next(&Amount::Fixed(2)),
        Duration::EndOfTurn,
    ))];
    const X: &[Ability] =
        &[Ability::spell().effect(&replace_until(&next(&Amount::X), Duration::EndOfTurn))];
    const ALWAYS: &[Ability] = &[Ability::spell().effect(&replace_until(
        &next(&Amount::Fixed(2)),
        Duration::Indefinite,
    ))];
    assert_eq!(checked(TWO), Ok(()));
    assert!(matches!(checked(X), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(ALWAYS), Err(Malformed::NotYet(_))));
}

/// "During that player's next turn" is said only of a ban on casting and of a skipped step or
/// phase, and "during its controller's next turn" of a requirement to attack on a creature an effect names: those alone wait for a turn
/// to begin.
#[test]
fn only_a_casting_ban_a_skip_or_an_attack_requirement_waits_for_a_players_next_turn() {
    const fn next_turn(rule: &'static RuleChange) -> Effect {
        change_rule(rule, Duration::DuringTheirNextTurn)
    }
    const fn casting(when: When) -> RuleChange {
        RuleChange {
            players: Players::EachOpponent,
            what: Governed::CastSpells(Filter::Any),
            when,
        }
    }
    const NO_ATTACKS: RuleChange = RuleChange {
        players: Players::EachOpponent,
        what: Governed::Attack(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Any,
        }),
        when: When::Never,
    };
    const fn no_combat(when: When) -> RuleChange {
        RuleChange {
            players: Players::Target(crate::SpecIx::new(0)),
            what: Governed::TakePhase(crate::TurnPhase::Combat),
            when,
        }
    }
    const SKIP: &[Ability] = &[Ability::spell()
        .targeting(&[crate::TargetSpec::opponent()])
        .effect(&next_turn(&no_combat(When::Never)))];
    const COMBAT: &[Ability] = &[Ability::spell()
        .targeting(&[crate::TargetSpec::opponent()])
        .effect(&next_turn(&no_combat(When::AsUsual)))];
    const BAN: &[Ability] = &[Ability::spell().effect(&next_turn(&casting(When::Never)))];
    const FLASH: &[Ability] = &[Ability::spell().effect(&next_turn(&casting(When::AsInstant)))];
    const ATTACKS: &[Ability] = &[Ability::spell().effect(&next_turn(&NO_ATTACKS))];
    const LARGER: &[Ability] = &[Ability::spell().effect(&modify(
        Objects::This,
        &[Modification::ModifyPt(1, 1)],
        Duration::DuringTheirNextTurn,
    ))];
    const TARGET: Objects = Objects::Target(crate::SpecIx::new(0));
    const LURE: &[Ability] = &[Ability::spell()
        .targeting(&[crate::TargetSpec::creature()])
        .effect(&next_turn(&RuleChange {
            players: Players::You,
            what: Governed::AttacksPermanentIfAble(TARGET, Objects::This),
            when: When::AsUsual,
        }))];
    assert_eq!(checked(BAN), Ok(()));
    assert_eq!(checked(SKIP), Ok(()));
    assert_eq!(checked(LURE), Ok(()));
    for refused in [FLASH, COMBAT, ATTACKS, LARGER] {
        assert_eq!(checked(refused), Err(Malformed::DuringTheirNextTurn));
    }
}

/// "Until that player's next turn" is said only of a rule change, and of one player that an effect
/// can find as it begins: a target or "that player".
#[test]
fn only_a_rule_change_lasts_until_one_players_next_turn() {
    const TARGET: Players = Players::Target(crate::SpecIx::new(0));
    const fn until(players: &'static Players) -> Effect {
        change_rule(
            &RuleChange {
                players: TARGET,
                what: Governed::Player(crate::PlayerRules::LIFE_CANT_CHANGE),
                when: When::AsUsual,
            },
            Duration::UntilTheirNextTurn(players),
        )
    }
    const CHOSEN: &[Ability] = &[Ability::spell()
        .targeting(&[crate::TargetSpec::opponent()])
        .effect(&until(&TARGET))];
    const EACH: &[Ability] = &[Ability::spell()
        .targeting(&[crate::TargetSpec::opponent()])
        .effect(&until(&Players::EachOpponent))];
    const LARGER: &[Ability] = &[Ability::spell()
        .targeting(&[crate::TargetSpec::opponent()])
        .effect(&modify(
            Objects::This,
            &[Modification::ModifyPt(1, 1)],
            Duration::UntilTheirNextTurn(&TARGET),
        ))];
    assert_eq!(checked(CHOSEN), Ok(()));
    for refused in [EACH, LARGER] {
        assert_eq!(checked(refused), Err(Malformed::UntilTheirNextTurn));
    }
}

/// "Prevent all damage ... for as long as [this permanent] remains on the battlefield" is a
/// shield on a target or on the source. One on a group would end with the turn, so no card may
/// say it, and nor may a spell, which has no permanent to remain.
#[test]
fn only_a_shield_on_a_target_or_its_source_lasts_while_the_source_remains() {
    use crate::effect::build::{permanents, prevent_all_damage_while_source_remains, target};
    use crate::{PreventSide, Recipients};
    const ONE: Effect =
        prevent_all_damage_while_source_remains(Recipients::Permanents(target()), PreventSide::By);
    const GROUP: Effect = prevent_all_damage_while_source_remains(
        Recipients::Permanents(permanents(Filter::Any)),
        PreventSide::By,
    );
    const SPEC: &TargetSpec = &TargetSpec::creature();
    const ABILITY: &[Ability] = &[Ability::triggered(&Trigger::ENTERS)
        .target(SPEC)
        .effect(&ONE)];
    const ON_GROUP: &[Ability] = &[Ability::triggered(&Trigger::ENTERS).effect(&GROUP)];
    const SPELL: &[Ability] = &[Ability::spell().target(SPEC).effect(&ONE)];
    assert_eq!(checked(ABILITY), Ok(()));
    assert_eq!(checked(ON_GROUP), Err(Malformed::WhileSource));
    assert_eq!(checked(SPELL), Err(Malformed::WhileSource));
}

/// "Until the end of defending player's next turn, that player gets two rad counters whenever they
/// cast a spell": "their" is the player the ability is about, so one about nobody can't say it. Of
/// a player's spells only this turn and their next one are durations the rules read.
#[test]
fn a_trigger_until_the_end_of_their_next_turn_is_about_a_player() {
    use crate::effect::build::{add_player_counters, grant_trigger, grant_trigger_about};
    const fn granted(grant: &'static Effect, casts: &'static Trigger) -> [Ability; 2] {
        const RAD: Effect = add_player_counters(Players::ThatPlayer, CounterKind::Rad, 2);
        [
            Ability::triggered(&Trigger::ATTACKS).effect(grant),
            Ability::triggered(casts).effect(&RAD),
        ]
    }
    const ABOUT: Effect = grant_trigger_about(1, Players::DefendingPlayer);
    const ABOUT_NOBODY: Effect = grant_trigger(1);
    const THEIRS: Trigger = Trigger::casts(Players::ThatPlayer, Filter::Any);
    const LASTING: Trigger = THEIRS.until(Duration::EndOfTheirNextTurn);
    const ANYONES: Trigger =
        Trigger::casts(Players::EachPlayer, Filter::Any).until(Duration::EndOfTheirNextTurn);
    const FOR_GOOD: Trigger = THEIRS.until(Duration::Indefinite);
    const GOOD: &[Ability] = &granted(&ABOUT, &LASTING);
    const NOBODYS: &[Ability] = &granted(&ABOUT_NOBODY, &ANYONES);
    const ENDLESS: &[Ability] = &granted(&ABOUT, &FOR_GOOD);
    assert_eq!(checked(GOOD), Ok(()));
    assert_eq!(checked(NOBODYS), Err(Malformed::Delayed));
    assert_eq!(checked(ENDLESS), Err(Malformed::Delayed));
}
