//! Two abilities printed as one paragraph.

use super::super::Ctx;
use super::super::abilities::{BURIED, sentences};
use super::super::chosen::as_enters_other_than;
use super::super::replacements::choose_together;
use super::super::unpreventable::unpreventable_under;
use super::super::words;
use super::with_flavor_word;
use crate::ability::{Ability, AbilityKind, Behavior};
use crate::continuous::{AbilitySources, Governed, Replaced, Replacement, Rewrite, When};
use crate::cost::CastingKind;
use crate::definition::Face;
use crate::filter::Filter;
use crate::mana::{ManaColor, ManaSet, Term};
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{
    ChosenKind, Colors, Condition, Keywords, Modification, Objects, Players, TurnPhase, TurnPoint,
    ZoneSet,
};

/// Two abilities printed as one paragraph: two triggered abilities of the object with one
/// effect, "Whenever this permanent enters or attacks, create two ...", or "enters tapped" and
/// "enters with counters", "This creature enters tapped with a stun counter on it."
/// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)).
pub(in crate::render) fn merged(
    ctx: &mut Ctx,
    before: &Ability,
    ability: &Ability,
) -> Option<String> {
    // The wording recorded for the first of the two is that of the whole paragraph.
    let recorded = ctx.face.and_then(|face| face.wording_of(before));
    let wording = std::mem::replace(&mut ctx.wording, recorded);
    let written = std::mem::take(&mut ctx.joins_written);
    let named = ctx.named_objects.take();
    let text = any_color(ctx, before, ability)
        .or_else(|| as_one(ctx, before, ability))
        .map(|text| ctx.reworded(text));
    ctx.named_objects.replace(named);
    (ctx.wording, ctx.joins_written) = (wording, written);
    text
}

fn as_one(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    // The last is ahead of the joins of a rule and a layer, which would name the permanents alone.
    if let Some(text) = either_zone(ctx, before, ability)
        .or_else(|| super::last_chosen::identity(ctx, before, ability))
        .or_else(|| ctx.you_and_permanents_protected(before, ability))
        .or_else(|| alike_for_players(ctx, before, ability))
    {
        return Some(text);
    }
    if let Some((kind, amount)) = discounted_and_protected(before, ability) {
        use super::super::filters::Kind;
        let spells = ctx.noun(kind, Kind::Spell).plural(Kind::Spell);
        return Some(sentences(&[format!(
            "{spells} you cast cost {{{amount}}} less to cast and can't be countered"
        )]));
    }
    if first_discounted_with_flash(before, ability) {
        let costs = ctx.paragraph(before);
        let costs = costs.strip_suffix('.')?;
        return Some(format!("{costs} and can be cast as though it had flash."));
    }
    if prohibitions_join(before, ability) {
        return ctx.joined_prohibitions(before, ability);
    }
    if graveyard_lock(before, ability) {
        return Some(sentences(&[
            "players can't cast spells from graveyards or activate abilities of cards in graveyards"
                .to_owned(),
        ]));
    }
    if let Some(text) = cascade_twice(ctx, before, ability) {
        return Some(text);
    }
    if same_reveal_first_draw_on_your_turn(before, ability) {
        let first = ctx.paragraph(before);
        let second = ctx.paragraph(ability);
        let second = second
            .strip_prefix("Reveal the first card you draw on each of your turns. ")
            .or_else(|| second.strip_prefix("Reveal the first card you draw each turn. "))
            .unwrap_or(&second);
        return Some(format!("{first} {second}"));
    }
    if let Some(text) = entry_choice_or_its_mana(ctx, before, ability) {
        return Some(text);
    }
    if before.rule().is_some() && ability.rule().is_some() {
        // "When [this] enters and at the beginning of your first main phase, ...": one effect that starts
        // rule changes, whose trigger the joins below would write twice.
        if let Some(text) = merged_triggers(ctx, before, ability) {
            return Some(text);
        }
        if let (Governed::EnteringCausesNoTriggers(first), Governed::DyingCausesNoTriggers(second)) =
            (before.rule()?.what, ability.rule()?.what)
            && first == second
        {
            return Some(sentences(&[ctx.silent_event(first, "entering or dying")]));
        }
        if let Some(text) = (ctx.two_blocking_rules(before, ability))
            .or_else(|| ctx.cant_attack_block_or(before, ability))
            .or_else(|| ctx.stationing_and_crewing(before, ability))
        {
            return Some(text);
        }
        if let Some(text) = ctx.plays_from_zone(before, ability) {
            return Some(text);
        }
        let first = ctx.paragraph(before);
        let first = first.trim_end_matches('.').to_owned();
        let second = words::uncapitalized(&ctx.paragraph(ability));
        // "Enchanted permanent doesn't untap ... and its activated abilities can't be activated."
        let second = match second.split_once("'s ") {
            Some((whose, rest))
                if words::uncapitalized(&first).starts_with(&format!("{whose} ")) =>
            {
                format!("its {rest}")
            }
            _ => second,
        };
        // "This creature can't block and can't be blocked." names the object once.
        let second = ctx.without_shared_subject(&first, second);
        // "Enchanted creature can't block, and its activated abilities can't be activated."
        let comma = if second.starts_with("its ") && first.contains("can't") {
            ","
        } else {
            ""
        };
        return Some(format!("{first}{comma} and {second}"));
    }
    if let Some(text) = (ctx.layer_and_rule(before, ability))
        .or_else(|| ctx.rule_and_layer(before, ability))
        .or_else(|| ctx.lieutenant_bonus(before, ability))
        .or_else(|| ctx.two_layers(before, ability))
        .or_else(|| ctx.additional_pt(before, ability))
        .or_else(|| ctx.enters_tapped_with_counters(before, ability))
        .or_else(|| ctx.enters_or_turned_up_with_counters(before, ability))
        .or_else(|| ctx.enters_or_turned_up_as_form(before, ability))
        .or_else(|| ctx.enters_or_turned_up_as_copy(before, ability))
        .or_else(|| ctx.two_counters_under_one_condition(before, ability))
        .or_else(|| ctx.prevented_to_and_by(before, ability))
        .or_else(|| ctx.others_enter_by_mana_value(before, ability))
        .or_else(|| ctx.chooses_then_may_pay_life(before, ability))
        .or_else(|| ctx.looks_then_chooses(before, ability))
        .or_else(|| ctx.chooses_two(before, ability))
    {
        return Some(text);
    }
    merged_triggers(ctx, before, ability)
}

/// One triggered ability written once for the battlefield and once for the graveyard, because
/// it does nothing if its card changes zones before it resolves (see CR 400.7). It is printed as
/// one sentence whose intervening if names both zones.
fn either_zone(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    if before.trigger().is_none()
        || ability.trigger().is_none()
        || before.condition() != Some(&Condition::OnBattlefield(Objects::This))
        || ability.condition() != Some(&BURIED)
        || ability.zones() != ZoneSet::GRAVEYARD
    {
        return None;
    }
    let here = " if it's on the battlefield,";
    let buried = " if this card is in your graveyard,";
    let either = " if this card is in your graveyard or on the battlefield,";
    let text = ctx.paragraph(before);
    // Definitions can't be compared, so the two are one when they say the same besides where.
    let same = text.contains(here) && text.replacen(here, buried, 1) == ctx.paragraph(ability);
    same.then(|| text.replacen(here, either, 1))
}

/// Whether two abilities of `face` are printed in one paragraph.
pub(super) fn joins(face: &Face, before: &Ability, ability: &Ability) -> bool {
    ability.shares_paragraph()
        || joins_unmarked(before, ability)
        || or_the_chosen_color(face, before, ability)
        || cascades_twice(face, before, ability)
}

/// "[spells] have 'Cascade, cascade.'", of two rule changes that [`cascades_twice`] accepts.
fn cascade_twice(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    (ctx.face).filter(|face| cascades_twice(face, before, ability))?;
    let once = ctx.paragraph(before);
    let once = once.strip_suffix(" have cascade.")?;
    Some(format!("{once} have \"Cascade, cascade.\""))
}

/// Whether two rule changes give the same spells of the same players cascade as they are cast
/// ([`Governed::GrantCastAbility`]): "[spells] have 'Cascade, cascade.'"
fn cascades_twice(face: &Face, before: &Ability, ability: &Ability) -> bool {
    let given = |ability: &Ability| {
        let rule = ability.rule().filter(|_| ability.condition().is_none())?;
        match rule.what {
            Governed::GrantCastAbility { spells, grant }
                if face.grants[grant.index()].is_cascade() =>
            {
                Some((rule.players, spells))
            }
            _ => None,
        }
    };
    given(before).is_some_and(|first| given(ability) == Some(first))
}

/// Whether two abilities that no definition marks as one paragraph are printed as one.
fn joins_unmarked(before: &Ability, ability: &Ability) -> bool {
    prohibitions_join(before, ability)
        || any_color_joins(before, ability)
        || graveyard_lock(before, ability)
        || spells_and_lands_banned(before, ability)
        || discounted_and_protected(before, ability).is_some()
        || first_discounted_with_flash(before, ability)
        || same_reveal_first_draw_on_your_turn(before, ability)
        // "When you cast an Equipment spell this way", after the permission it is linked to.
        || (ability.trigger()).is_some_and(|t| matches!(t.event, TriggerEvent::PlaysThisWay))
        || choose_together(before, ability)
}

/// Two branches of "Reveal the first card you draw on each of your turns." printed as one
/// paragraph, such as land and nonland triggers.
fn same_reveal_first_draw_on_your_turn(before: &Ability, ability: &Ability) -> bool {
    matches!(
        (before.trigger(), ability.trigger()),
        (Some(first), Some(second))
            if first.event == second.event
                && matches!(
                    first.event,
                    TriggerEvent::RevealFirstDrawOnYourTurn
                        | TriggerEvent::RevealFirstDrawEachTurn
                )
    )
}

/// The two permissions that [`any_color_joins`] finds, as one sentence.
fn any_color(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    any_color_joins(before, ability)
        .then(|| ctx.joined_any_color(before, ability))
        .flatten()
}

/// "You may spend mana as though it were mana of any color to cast spells you don't own or to
/// activate abilities of permanents you control but don't own.": one permission about spells and
/// one about abilities, for the same player.
fn any_color_joins(before: &Ability, ability: &Ability) -> bool {
    matches!(
        (before.rule(), ability.rule()),
        (Some(first), Some(second))
            if matches!(first.what, Governed::SpendAsAnyColorToCast(_))
                && matches!(second.what, Governed::SpendAsAnyColor(_))
                && first.players == second.players
    ) && before.condition().is_none()
        && ability.condition().is_none()
}

/// "Players can't cast spells from graveyards or activate abilities of cards in graveyards.": two
/// bans on every player about one zone ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)).
fn graveyard_lock(before: &Ability, ability: &Ability) -> bool {
    use crate::{Filter, Players, Zone, ZoneSet};
    let (Some(first), Some(second)) = (before.rule(), ability.rule()) else {
        return false;
    };
    matches!(
        first.what,
        Governed::CastFromZone {
            zones,
            spells: Filter::Any,
        } if zones == ZoneSet::GRAVEYARD
    ) && matches!(
        second.what,
        Governed::ActivateAbilities {
            sources: AbilitySources::InZone(Zone::Graveyard),
            mana_abilities: true,
        }
    ) && first.players == Players::EachPlayer
        && second.players == Players::EachPlayer
        && first.when == When::Never
        && second.when == When::Never
        && before.condition().is_none()
        && ability.condition().is_none()
}

/// Two rules that limit the same players alike in two things, said as one.
fn alike_for_players(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    own_turns_joined(ctx, before, ability).or_else(|| {
        spells_and_lands_banned(before, ability).then(|| {
            (ctx.paragraph(before))
                .replacen("Each player", "Players", 1)
                .replacen("spells", "spells or play lands", 1)
        })
    })
}

/// "Players can cast spells and activate abilities only during their own turns.": casting and
/// activating limited alike for the same players
/// ([CR 102.1](https://yawgatog.com/resources/magic-rules/#R1021)).
fn own_turns_joined(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    let (first, second) = (before.rule()?, ability.rule()?);
    let alike = matches!(first.what, Governed::CastSpells(crate::Filter::Any))
        && matches!(
            second.what,
            Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: true,
            }
        )
        && first.when == When::OnlyOnOwnTurn
        && second.when == When::OnlyOnOwnTurn
        && first.players == second.players
        && before.condition() == ability.condition();
    alike.then(|| {
        let casting = ctx.paragraph(before);
        casting.replacen("cast spells", "cast spells and activate abilities", 1)
    })
}

/// "Players can't cast spells or play lands with a name originally printed in the Arabian Nights
/// expansion.": one filter of the spells and of the lands that players can't play.
fn spells_and_lands_banned(before: &Ability, ability: &Ability) -> bool {
    let (Some(first), Some(second)) = (before.rule(), ability.rule()) else {
        return false;
    };
    matches!(
        (first.what, second.what),
        (Governed::CastSpells(spells), Governed::PlayMatchingLands(&lands)) if spells == lands
    ) && first.when == When::Never
        && second.when == When::Never
        && first.players == Players::EachPlayer
        && second.players == Players::EachPlayer
        && before.condition().is_none()
        && ability.condition().is_none()
}

/// Two rules about the same spells their controller casts.
fn discounted_and_protected(before: &Ability, ability: &Ability) -> Option<(crate::Filter, u8)> {
    use crate::{Filter, SpellCost, Zone};
    let (cost, protection) = (before.rule()?, ability.rule()?);
    if let Governed::SpellCosts {
        spells,
        change: SpellCost::Less(n),
        nth: None,
    } = cost.what
        && let Governed::Counter(Objects::All {
            zone: Zone::Stack,
            filter: Filter::All(&[kind, Filter::WasCast]),
        }) = protection.what
        && cost.players == Players::You
        && protection.players == Players::You
        && kind == spells
        && before.condition().is_none()
        && ability.condition().is_none()
    {
        Some((kind, n))
    } else {
        None
    }
}

/// "The first creature spell you cast each turn costs {2} less to cast and can be cast as though it
/// had flash.": the cost of the first such spell, and a permission for as long as none was cast.
fn first_discounted_with_flash(before: &Ability, ability: &Ability) -> bool {
    let (Some(cost), Some(permission)) = (before.rule(), ability.rule()) else {
        return false;
    };
    matches!(
        (cost.what, permission.what, ability.condition().copied()),
        (
            Governed::SpellCosts {
                spells,
                change: crate::SpellCost::Less(_),
                nth: Some(1),
            },
            Governed::CastSpells(permitted),
            Some(Condition::Not(&Condition::CastSpellThisTurn(Players::You, &uncast))),
        ) if spells == permitted && spells == uncast
    ) && permission.when == When::AsInstant
        && cost.players == Players::You
        && permission.players == Players::You
        && before.condition().is_none()
}

/// "This land enters tapped. As it enters, choose a color.", or the mana ability that adds the
/// color a face may not choose joined with the one that adds the color chosen.
fn entry_choice_or_its_mana(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    if tapped_then_chooses_color(before, ability) {
        let first = format!("{} enters tapped", ctx.this);
        let shared = ability.replacement().and_then(|r| match r.rewrite {
            Rewrite::ChooseSharedCardType(n) => Some(n),
            _ => None,
        });
        let chooses = if let Some(cards) = shared {
            crate::render::chosen::shared_type_as_enters("it", cards)
        } else {
            match ability.replacement().and_then(excluded_colors) {
                Some(colors) => as_enters_other_than("it", colors),
                None => "as it enters, choose a color".to_owned(),
            }
        };
        return Some(sentences(&[first, chooses]));
    }
    if !(ctx.face).is_some_and(|face| or_the_chosen_color(face, before, ability)) {
        return None;
    }
    let fixed = ctx.paragraph(before);
    let fixed = fixed.strip_suffix('.')?;
    Some(format!("{fixed} or one mana of the chosen color."))
}

/// The colors a "choose a color other than red" replacement leaves out.
fn excluded_colors(replacement: &Replacement) -> Option<Colors> {
    match replacement.rewrite {
        Rewrite::Choose(ChosenKind::Color, Some(&Filter::Not(&Filter::ColorWords(words)))) => {
            Some(words.printed())
        }
        _ => None,
    }
}

/// "{T}: Add {R} or one mana of the chosen color." (Thriving Bluff): two mana abilities of one
/// cost, the fixed one of the color that the face's choice leaves out. A card that may choose its
/// fixed color too prints two abilities.
fn or_the_chosen_color(face: &Face, before: &Ability, ability: &Ability) -> bool {
    const CHOSEN: &[Term] = &[Term::chosen_color()];
    const COLORS: [ManaColor; 5] = [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
    ];
    if before.kind() != AbilityKind::Mana
        || ability.kind() != AbilityKind::Mana
        || ability.product() != CHOSEN
        || before.cost() != ability.cost()
    {
        return false;
    }
    let excluded = face
        .abilities
        .iter()
        .find_map(|a| a.replacement().and_then(excluded_colors));
    (COLORS.into_iter().zip(Colors::EACH))
        .any(|(mana, color)| excluded == Some(color) && before.produces() == ManaSet::one(mana))
}

/// "This land enters tapped. As it enters, choose a color.": two replacements of one entry
/// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)).
fn tapped_then_chooses_color(before: &Ability, ability: &Ability) -> bool {
    matches!(
        (before.replacement(), ability.replacement()),
        (
            Some(Replacement {
                replaces: Replaced::ThisEnters,
                rewrite: Rewrite::EntersTapped,
            }),
            Some(Replacement {
                replaces: Replaced::ThisEnters,
                rewrite: Rewrite::Choose(ChosenKind::Color, _) | Rewrite::ChooseSharedCardType(_),
            }),
        )
    )
}

const DURING_COMBAT: Condition = Condition::During {
    turn: None,
    point: TurnPoint::Phase(TurnPhase::Combat),
};

/// Whether two abilities are bans on the same players during your turn or during combat, which Oracle text says
/// in one sentence: "your opponents can't cast spells or activate abilities of ..."
/// ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)).
fn prohibitions_join(before: &Ability, ability: &Ability) -> bool {
    let (Some(first), Some(second)) = (before.rule(), ability.rule()) else {
        return false;
    };
    let your_turn = before.condition() == Some(&Condition::TurnOf(Players::You))
        && matches!(
            second.what,
            Governed::ActivateAbilities {
                sources: AbilitySources::Matching(_),
                mana_abilities: true,
            }
        );
    let during_combat = before.condition() == Some(&DURING_COMBAT)
        && matches!(
            second.what,
            Governed::ActivateAbilities {
                sources: AbilitySources::Any,
                mana_abilities: false,
            }
        );
    matches!(first.what, Governed::CastSpells(_))
        && (your_turn || during_combat)
        && first.players == second.players
        && first.when == When::Never
        && second.when == When::Never
        && before.condition() == ability.condition()
}

/// Adds a third rule change about the object to the sentence that says two: "Alexios attacks each
/// combat if able, can't be sacrificed, and can't attack its owner."
fn third_rule(ctx: &mut Ctx, before: &Ability, ability: &Ability, lines: &mut [String]) -> bool {
    let in_one_sentence = before.rule().is_some()
        && before.shares_paragraph()
        && ability.rule().is_some()
        && ability.shares_paragraph()
        && before.condition() == ability.condition();
    if !in_one_sentence {
        return false;
    }
    let Some(last) = lines.last_mut() else {
        return false;
    };
    let said = words::uncapitalized(&ctx.paragraph(ability));
    let Some((first, second)) = (last.strip_suffix('.')).and_then(|two| two.split_once(" and "))
    else {
        return false;
    };
    let first = first.trim_end_matches(',');
    let third = ctx.without_shared_subject(first, said);
    if !second.starts_with("can't ") || !third.starts_with("can't ") {
        return false;
    }
    *last = format!("{first}, {second}, and {third}");
    true
}

/// Says `ability` in the last paragraph, which says `before` and what came before it: a third rule
/// change ([`third_rule`]), haste beside the counters a permanent enters with, or hexproof of a
/// second group of permanents.
pub(super) fn continues_paragraph(
    ctx: &mut Ctx,
    before: &Ability,
    ability: &Ability,
    lines: &mut [String],
) -> bool {
    ctx.same_ban_is_true(before, ability, lines)
        || third_rule(ctx, before, ability, lines)
        || after_crew_ban(ctx, before, ability, lines)
        || and_with_haste(ability, lines)
        || ctx.and_others_have_hexproof(ability, lines)
        || uncounterable_and_unpreventable(ctx, before, ability, lines)
}

/// "Banefire deals X damage to any target." and in a paragraph of its own "If X is 5 or more, this
/// spell can't be countered and the damage can't be prevented.": a spell whose damage can't be
/// prevented under the condition of the ability after it, which keeps it from being countered. The
/// first paragraph says the damage once (`Ctx::unpreventable_by_rider`).
fn uncounterable_and_unpreventable(
    ctx: &mut Ctx,
    before: &Ability,
    ability: &Ability,
    lines: &mut [String],
) -> bool {
    let (Some(rule), Some(condition), Some(last)) =
        (ability.rule(), ability.condition(), lines.last_mut())
    else {
        return false;
    };
    let said =
        matches!(before.body(), Behavior::Data(effect) if unpreventable_under(effect, condition));
    if !said || !matches!(rule.what, Governed::Counter(Objects::This)) {
        return false;
    }
    ctx.begin(&[], None);
    // The spell is "this spell" here, as these cards print it, and not its name.
    let kept = ctx.rule_change(rule).replacen(&ctx.this, "this spell", 1);
    let mut second = words::sentence(&format!(
        "if {}, {kept} and the damage can't be prevented",
        ctx.condition(*condition)
    ));
    let face = ctx.face;
    if let Some(face) = face
        && let Some(at) = face.abilities.iter().position(|a| std::ptr::eq(a, ability))
    {
        second = with_flavor_word(face, at, second);
    }
    last.push('\n');
    last.push_str(&second);
    true
}

/// "Enchanted permanent can't attack, block, or crew Vehicles. Its activated abilities can't be
/// activated unless they're mana abilities.": a rule about the abilities of the permanent that the
/// sentence before keeps from crewing, said in a sentence of its own.
fn after_crew_ban(
    ctx: &mut Ctx,
    before: &Ability,
    ability: &Ability,
    lines: &mut [String],
) -> bool {
    let crew = matches!(before.rule().map(|rule| rule.what), Some(Governed::Crew(_)));
    if !crew || !ability.shares_paragraph() {
        return false;
    }
    let Some(last) = lines.last_mut() else {
        return false;
    };
    let said = ctx.paragraph(ability);
    let Some((_, rest)) = said
        .split_once("'s ")
        .filter(|(whose, _)| last.starts_with(whose))
    else {
        return false;
    };
    last.push_str(" Its ");
    last.push_str(rest);
    true
}

/// "... on it and with haste.": a haste that a kicked permanent has, said at the end of the
/// sentence of the counters it enters with.
fn and_with_haste(ability: &Ability, lines: &mut [String]) -> bool {
    let Some(line) = lines.last_mut().filter(|_| ability.shares_paragraph()) else {
        return false;
    };
    let haste = ability.layer().is_some_and(|layer| {
        layer.affected == Objects::This
            && layer.condition == Some(Condition::Paid(CastingKind::Kicker))
            && layer.modifications == [Modification::AddKeywords(Keywords::HASTE)]
    });
    let counters = line.contains("was kicked, it enters with ") && line.ends_with(" on it.");
    if haste && counters {
        line.truncate(line.len() - 1);
        line.push_str(" and with haste.");
    }
    haste && counters
}

/// Whether the two triggers are of one event, of the object and of what it is attached to.
fn is_this_or_host(first: &Trigger, second: &Trigger) -> bool {
    first.event == second.event
        && matches!(
            (first.subject, second.subject),
            (Subject::This, Subject::AttachedTo)
        )
}

/// "Whenever this creature or enchanted creature deals combat damage to a player".
fn this_or_host_lead(ctx: &mut Ctx, first: &Trigger) -> String {
    let host = ctx.attached_to();
    let verb = ctx.event_verb(first);
    format!("whenever {} or {host} {verb}", ctx.this)
}

/// Lead clause for two triggers with different events combined into one paragraph,
/// stripping a repeated leading player phrase when both triggers share the same `whose` player.
fn either_trigger_lead(
    ctx: &mut Ctx,
    first: &Trigger,
    second: &Trigger,
    ability: &Ability,
) -> Option<String> {
    let second_text = ctx.trigger_text(second);
    let second_body = second_text.strip_prefix("whenever ")?;
    let first_text = ctx.trigger_text(first);
    let prefix = (first.whose == second.whose)
        .then_some(match first.whose {
            Players::You => Some("you "),
            Players::EachOpponent => Some("an opponent "),
            Players::EachPlayer => Some("a player "),
            _ => None,
        })
        .flatten()
        .filter(|p| first_text.starts_with(&format!("whenever {p}")));
    let second_body = prefix
        .and_then(|p| second_body.strip_prefix(p))
        .unwrap_or(second_body);
    let first_text = match first_text.strip_prefix("whenever ") {
        Some(rest) if super::super::abilities::removes_its_source(ability.body()) => {
            format!("when {rest}")
        }
        _ => first_text,
    };
    Some(format!("{first_text} or {second_body}"))
}

/// The events of the abilities that the paragraph lists before `before` for the same object
/// and effect, in order. With `before` and the one after it they are one list: "Whenever this
/// creature attacks, blocks, or becomes the target of a spell, ...".
fn earlier_verbs(ctx: &mut Ctx, before: &Ability) -> Vec<String> {
    let Some(face) = ctx.face else {
        return Vec::new();
    };
    let Some(mut at) = face.abilities.iter().position(|a| std::ptr::eq(a, before)) else {
        return Vec::new();
    };
    let mut verbs = Vec::new();
    while at > 0 && face.abilities[at].shares_paragraph() {
        let prior = &face.abilities[at - 1];
        let Some(trigger) = prior.trigger() else {
            break;
        };
        let same = matches!(
            (prior.body(), before.body()),
            (Behavior::Data(a), Behavior::Data(b)) if std::ptr::eq(a, b)
        );
        if !same
            || !matches!(trigger.subject, Subject::This)
            || prior.targets() != before.targets()
            || prior.condition().is_some()
            || prior.modes().is_some()
        {
            break;
        }
        verbs.push(ctx.event_verb(trigger));
        at -= 1;
    }
    verbs.reverse();
    verbs
}

/// "attacks or blocks", "attacks, blocks, or becomes the target of a spell".
fn any_of(verbs: &[String]) -> String {
    match verbs {
        [rest @ .., last] if rest.len() > 1 => format!("{}, or {last}", rest.join(", ")),
        _ => verbs.join(" or "),
    }
}

/// Two triggered abilities of the object with one effect.
fn merged_triggers(ctx: &mut Ctx, before: &Ability, ability: &Ability) -> Option<String> {
    let (Some(first), Some(second)) = (before.trigger(), ability.trigger()) else {
        return None;
    };
    // Two triggers choosing among the same modes are one "Whenever this creature enters or
    // attacks, choose one —".
    let same_modes = match (before.modes(), ability.modes()) {
        (Some(a), Some(b)) => std::ptr::eq(a, b),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    };
    let same_effect = match (before.body(), ability.body()) {
        (Behavior::Data(a), Behavior::Data(b)) => std::ptr::eq(a, b),
        (Behavior::Data(_), Behavior::Custom(_))
        | (Behavior::Custom(_), Behavior::Data(_) | Behavior::Custom(_)) => false,
    };
    let of_this = matches!(first.subject, Subject::This) && matches!(second.subject, Subject::This);
    let same_other = !of_this
        && matches!(
            (first.subject, second.subject),
            (Subject::Another(_), Subject::Another(_)) | (Subject::A(_), Subject::A(_))
        )
        && ctx.trigger_text(first).strip_suffix(&ctx.event_verb(first))
            == ctx
                .trigger_text(second)
                .strip_suffix(&ctx.event_verb(second));
    // "When this creature enters and whenever it attacks while saddled, ...": only the second
    // trigger has a condition, which it asks as it triggers.
    let attacks_later = of_this
        && first.is_this(TriggerEvent::Enters)
        && second.is_this(TriggerEvent::Attacks)
        && ability.condition().is_some()
        && ability.condition_at_trigger_only();
    if !same_effect
        || !same_modes
        || before.targets() != ability.targets()
        || before.condition().is_some()
        || ability.condition().is_some() && !attacks_later
    {
        return None;
    }
    // "When this enchantment enters and at the beginning of your upkeep, ..."
    let enters_and_later = first.is_this(TriggerEvent::Enters)
        && matches!(second.event, TriggerEvent::Draws(_) | TriggerEvent::Step(_));
    // "Whenever you cast a black spell or a Swamp you control enters": two events of different
    // things that the card says in one paragraph.
    let either = !same_other && !enters_and_later && !of_this && ability.shares_paragraph();
    let this_or_host = either && is_this_or_host(first, second);
    if !same_other && !enters_and_later && !of_this && !either {
        return None;
    }
    ctx.begin(ability.targets(), ability.trigger());
    let of_this = of_this && !enters_and_later;
    let lead = if attacks_later {
        let later = format!("whenever it {}", ctx.event_verb(second));
        let later = ctx.trigger_condition(later, ability);
        format!("{} and {later}", ctx.trigger_text(first))
    } else if of_this {
        let word = if ctx.trigger_text(first).starts_with("whenever ")
            || ctx.trigger_text(second).starts_with("whenever ")
        {
            "whenever"
        } else {
            "when"
        };
        let mut verbs = earlier_verbs(ctx, before);
        verbs.push(ctx.event_verb(first));
        verbs.push(ctx.event_verb(second));
        format!("{word} {} {}", ctx.this, any_of(&verbs))
    } else if this_or_host {
        this_or_host_lead(ctx, first)
    } else if either {
        either_trigger_lead(ctx, first, second, ability)?
    } else if same_other {
        format!("{} or {}", ctx.trigger_text(first), ctx.event_verb(second))
    } else {
        format!(
            "{} and {}",
            ctx.trigger_text(first),
            ctx.trigger_text(second)
        )
    };
    // The lead names the object, so the damage it deals is "it" that deals it: "When this
    // creature enters or leaves the battlefield, it deals 1 damage to target player".
    ctx.this_is_it = of_this
        && matches!(
            ability.body(),
            Behavior::Data(crate::Effect::DealDamage { .. })
        );
    if let Some(modal) = ability.modes() {
        return Some(ctx.modal_after(&lead, ability, modal));
    }
    let mut clauses = ctx.body(ability.body());
    ctx.this_is_it = false;
    match clauses.first_mut() {
        Some(clause) => *clause = format!("{lead}, {clause}"),
        None => clauses.push(lead),
    }
    Some(sentences(&clauses))
}
