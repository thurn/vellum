//! The keyword lines of a casting option: kicker, impending, evoke, emerge, harmonize, dash and the
//! alternative costs no keyword names.

use super::super::abilities::{blitz_line, warp_line};
use super::super::filters::Kind;
use super::super::words::{capitalized, list, mana_text, with_article};
use super::Ctx;
use super::face_down_line;
use crate::CounterKind;
use crate::characteristics::Types;
use crate::cost::{
    CastingOption, Cost, CostAction, CostKeyword, CostPart, Measure, ReducingKeyword,
};
use crate::filter::Filter;
use crate::mana::ManaCost;

/// What the face says may pay for the {X} of its mana cost: "Spend only black mana on X.", or the same of
/// two colors.
pub(super) fn x_restriction(face: &crate::Face) -> Option<String> {
    let one = face
        .x_mana()
        .map(super::super::words::x_spending_restriction);
    one.or_else(|| face.x_colors().map(super::super::words::x_spending_colors))
}

/// "Spend only colored mana on X. No more than one mana of each color may be spent this way.", the line
/// after the kicker whose {X} it is about.
pub(super) fn kicker_x_restriction(option: CastingOption) -> Option<String> {
    option.spends_one_of_each_color_on_x().then(|| {
        "Spend only colored mana on X. No more than one mana of each color may be spent this way."
            .to_owned()
    })
}

/// A casting option's keyword line, if it is printed `first` (kicker, offspring,
/// impending, cleave, an alternative cost no keyword names) or last (overload, evoke):
/// "Kicker {X}. X can't be 0.", "Impending 4—{2}{W}{W}", "Evoke—Exile a blue card from your hand.", "You
/// may pay 1 life and exile a blue card from your hand rather than pay this spell's mana
/// cost."
/// ([CR 702.33a](https://yawgatog.com/resources/magic-rules/#R70233a),
/// [CR 702.176a](https://yawgatog.com/resources/magic-rules/#R702176a),
/// [CR 702.96a](https://yawgatog.com/resources/magic-rules/#R70296a),
/// [CR 702.148a](https://yawgatog.com/resources/magic-rules/#R702148a),
/// [CR 702.74a](https://yawgatog.com/resources/magic-rules/#R70274a),
/// [CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)).
pub(super) fn casting_line(
    ctx: &mut Ctx,
    types: Types,
    option: CastingOption,
    first: bool,
) -> Option<String> {
    let line = match option {
        // Gift's line is its second ability's ([`super::abilities::gift`]), which says what the
        // gift is.
        CastingOption::Fuse | CastingOption::Gift => return None,
        // A kicker with parts other than mana is written after a dash, its mana first:
        // "Kicker—Sacrifice a creature."
        CastingOption::Kicker { cost, .. } if option.spends_one_of_each_color_on_x() => {
            (true, format!("Kicker {}", mana_text(cost)))
        }
        CastingOption::Kicker { cost, parts, .. } if !parts.is_empty() => (
            true,
            format!("Kicker\u{2014}{}.", dashed_cost(ctx, cost, parts)),
        ),
        CastingOption::Kicker { cost, min_x, .. } => {
            let mut line = format!("Kicker {}", mana_text(cost));
            if min_x > 0 && cost.x > 0 {
                line.push_str(". X can't be ");
                line.push_str(&(min_x - 1).to_string());
                line.push('.');
            }
            (true, line)
        }
        CastingOption::StickerKicker(cost) => (true, format!("Sticker kicker {}", mana_text(cost))),
        CastingOption::Offspring(cost) => (true, format!("Offspring {}", mana_text(cost))),
        // A replicate cost that is not mana is written after a dash, as a kicker's is:
        // "Replicate—Pay {E}{E}{E}."
        CastingOption::Replicate { cost, parts } if !parts.is_empty() => (
            true,
            format!("Replicate\u{2014}{}.", dashed_cost(ctx, cost, parts)),
        ),
        CastingOption::Replicate { cost, .. } => {
            let cost = mana_text(cost);
            (true, format!("Replicate {cost}"))
        }
        CastingOption::ReducingSacrifice { filter, less } => {
            (true, reducing_sacrifice_line(ctx, filter, less))
        }
        CastingOption::OptionalSacrificeMany { filter } => (true, {
            let noun = ctx.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            let each = given_up(filter);
            format!(
                "As an additional cost to cast this spell, you may sacrifice one or more {noun}. \
                 When you do, copy this spell for each {each} sacrificed this way."
            )
        }),
        CastingOption::ReducingExileFromHand { filter, less } => {
            let exiled = format!("exile any number of {}", ctx.cards_in_your_hand(filter));
            (true, reducing_line(&exiled, less, "card exiled"))
        }
        CastingOption::ReducingExileFromGraveyard { filter, less } => {
            let exiled = format!(
                "exile any number of {}",
                ctx.cards_in_your_graveyard(filter)
            );
            (true, reducing_line(&exiled, less, "card exiled"))
        }
        CastingOption::ReducingTap { filter, less } => {
            let tapped = format!("tap any number of {}", ctx.untapped_you_control(filter));
            let each = format!("{} tapped", given_up(filter));
            (true, reducing_line(&tapped, less, &each))
        }
        CastingOption::RemoveCountersForReduction { counter, generic } => {
            let [CostPart::Chosen(CostAction::RemoveCounter(Some(kind)), chosen)] = counter.parts()
            else {
                unreachable!("the card table refuses any other cost of this option");
            };
            let among = ctx
                .noun(chosen.filter, Kind::Permanent)
                .plural(Kind::Permanent);
            let removed = format!(
                "remove any number of {} counters from among {among} you control",
                kind.name()
            );
            (true, reducing_line(&removed, generic, "counter removed"))
        }
        CastingOption::Awaken { cost, counters } => {
            let price = mana_text(cost);
            let count = super::super::words::counted(counters, "+1/+1 counter", "+1/+1 counters");
            (
                false,
                format!(
                    "Awaken {counters}—{price} (If you cast this spell for {price}, also put {count} on target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)"
                ),
            )
        }
        CastingOption::Impending { cost, counters } => (
            true,
            format!("Impending {counters}\u{2014}{}", mana_text(cost)),
        ),
        CastingOption::Rewritten { keyword, cost, .. } => {
            let (name, reminder, first) = keyword.words();
            let line = match reminder {
                Some(reminder) => format!("{name} {} ({reminder})", mana_text(cost)),
                None => format!("{name} {}", mana_text(cost)),
            };
            (first, line)
        }
        // CR 702.140a: "Mutate [cost]", the first line of a mutating creature card.
        CastingOption::Mutate { cost, .. } => (true, format!("Mutate {}", mana_text(cost))),
        CastingOption::Morph(cost) => (false, face_down_line(ctx, "Morph", cost)),
        CastingOption::Megamorph(cost) => (true, face_down_line(ctx, "Megamorph", cost)),
        CastingOption::Disguise(cost) => (true, face_down_line(ctx, "Disguise", cost)),
        CastingOption::DisguiseReduced { cost, less } => (true, {
            let line = face_down_line(ctx, "Disguise", cost);
            super::reduced_line(ctx, &line, *less)
        }),
        CastingOption::Dash(cost) => (
            false,
            format!(
                "Dash {} (You may cast this spell for its dash cost. If you do, it gains haste, \
                 and it's returned from the battlefield to its owner's hand at the beginning \
                 of the next end step.)",
                mana_text(cost)
            ),
        ),
        CastingOption::Warp { cost, parts } => (false, warp_line(ctx, types, cost, parts)),
        CastingOption::Evoke { cost, parts } => {
            let line = if parts.is_empty() {
                format!("Evoke {}", mana_text(cost))
            } else {
                let mut actions = ctx.cost_actions(Cost::of_parts(parts));
                if !cost.is_zero() {
                    actions.insert(0, mana_text(cost));
                }
                format!("Evoke\u{2014}{}.", capitalized(&list(&actions, "and")))
            };
            (false, line)
        }
        CastingOption::Alternative {
            condition,
            cost,
            parts,
        } => (
            true,
            ctx.alternative_casting(Cost::of(cost, parts), condition, false),
        ),
        CastingOption::AlternativeAsInstant {
            condition,
            cost,
            parts,
        } => (
            true,
            ctx.alternative_casting(Cost::of(cost, parts), condition, true),
        ),
        CastingOption::AlternativeFrom { cost, from } => {
            let pay = ctx.alternative_casting(Cost::of(cost, &[]), None, false);
            let sources = super::super::words::plural(from.name());
            (
                true,
                format!("{pay} Spend only mana produced by {sources} to cast it this way."),
            )
        }
        // The prototype line (see CR 702.160a), the first line of the text.
        CastingOption::Prototype {
            cost,
            power,
            toughness,
        } => (
            true,
            format!("Prototype {} \u{2014} {power}/{toughness}", mana_text(cost)),
        ),
        // The last line: escape (see CR 702.138a) or flashback (see CR 702.34a) with its cost.
        CastingOption::Escape { .. }
        | CastingOption::Flashback { .. }
        | CastingOption::FlashbackMinX { .. } => (false, graveyard_line(ctx, option)),
        // CR 702.94a: "Miracle [cost]", the last line of the text. Its triggered ability
        // ([`crate::Ability::miracle`]) prints nothing of its own.
        CastingOption::Miracle(cost) => (
            false,
            format!(
                "Miracle {} (You may cast this card for its miracle cost when you draw it if \
                 it's the first card you drew this turn.)",
                mana_text(cost)
            ),
        ),
        // CR 702.35a: "Madness [cost]", the last line of the text, which also says the discard
        // into exile ([`crate::Ability::madness`]), an ability that prints nothing of its own.
        CastingOption::MadnessPaying { cost, parts } => {
            let mut actions = ctx.cost_actions(Cost::of_parts(parts));
            for action in &mut actions {
                *action = capitalized(action);
            }
            actions.insert(0, mana_text(cost));
            (
                false,
                format!(
                    "Madness\u{2014}{}. (If you discard this card, discard it into exile. When \
                     you do, cast it for its madness cost or put it into your graveyard.)",
                    actions.join(", ")
                ),
            )
        }
        CastingOption::Madness(cost) => (
            false,
            format!(
                "Madness {} (If you discard this card, discard it into exile. When you do, cast \
                 it for its madness cost or put it into your graveyard.)",
                mana_text(cost)
            ),
        ),
        // Foretell's keyword line, which also says its special action
        // ([`crate::Ability::foretell`]).
        CastingOption::Foretell(cost) => (
            false,
            format!(
                "Foretell {} (During your turn, you may pay {{2}} and exile this card from your \
                 hand face down. Cast it on a later turn for its foretell cost.)",
                mana_text(cost)
            ),
        ),
        CastingOption::Blitz { cost, parts } => (false, blitz_line(ctx, cost, parts)),
        // Harmonize's line is the last of the text, as jump-start's, and emerge's and offering's
        // the first.
        CastingOption::Reduced {
            keyword,
            cost,
            parts,
        } => (
            !keyword.exiles_on_leave(),
            reduced_line(ctx, keyword, cost, parts),
        ),
        CastingOption::Bestow { cost, parts } => (
            true,
            if parts.is_empty() {
                format!("Bestow {}", mana_text(cost))
            } else {
                // "Bestow--{R}, Collect evidence 6."
                let mut actions = ctx.cost_actions(Cost::of_parts(parts));
                if let Some(first) = actions.first_mut() {
                    *first = capitalized(first);
                }
                if !cost.is_zero() {
                    actions.insert(0, mana_text(cost));
                }
                format!("Bestow\u{2014}{}.", actions.join(", "))
            },
        ),
        CastingOption::Disturb(cost) => (false, format!("Disturb {}", mana_text(cost))),
        CastingOption::MoreThanMeetsTheEye(cost) => {
            (true, format!("More Than Meets the Eye {}", mana_text(cost)))
        }
        CastingOption::FromExile => (false, "You may cast this card from exile.".to_owned()),
        CastingOption::Retrace => (false, "Retrace".to_owned()),
        CastingOption::Assist => (true, "Assist".to_owned()),
        // An ability no keyword names, in its Oracle words, the last line of the text.
        CastingOption::FromGraveyard {
            only_if,
            parts,
            enters_with,
        } => (false, from_graveyard_line(ctx, only_if, parts, enters_with)),
        CastingOption::FromGraveyardAlt { cost, parts } => {
            let mut costs = vec![format!("paying {}", mana_text(cost))];
            costs.extend(ctx.cost_gerunds(Cost::of_parts(parts)));
            let line = format!(
                "You may cast this card from your graveyard by {} rather than paying its mana cost.",
                list(&costs, "and")
            );
            (false, line)
        }
        CastingOption::FromGraveyardAltExiled { only_if, cost } => {
            let condition = ctx.condition(*only_if);
            let line = format!(
                "As long as {condition}, you may cast this card from your graveyard by paying {} \
                 rather than paying its mana cost. If you cast this card this way and it would be \
                 put into your graveyard, exile it instead.",
                mana_text(cost)
            );
            (false, line)
        }
        CastingOption::FromGraveyardExiled { only_if } => {
            let condition = ctx.condition(*only_if);
            let line = format!(
                "You may cast this card from your graveyard as long as {condition}. If you cast it \
                 this way and it would be put into your graveyard, exile it instead."
            );
            (false, line)
        }
        CastingOption::Bargain => (true, "Bargain".to_owned()),
        CastingOption::Teamwork(n) => (true, format!("Teamwork {n}")),
        CastingOption::TeamworkFlash(n) => (
            true,
            format!(
                "Teamwork {n}\nYou may cast this spell as though it had flash if it's cast using \
                 teamwork."
            ),
        ),
        CastingOption::Casualty(n) => (true, format!("Casualty {n}")),
        CastingOption::CasualtyX { except } => (true, ctx.casualty_x_line(except)),
        // Conspire's line is the last of the text, and says its copy too ([`crate::cost::COPY_ON_CAST`]).
        CastingOption::Conspire => (false, "Conspire".to_owned()),
        // Collecting evidence as an additional cost (see CR 701.59c), in its Oracle words.
        CastingOption::Evidence(n) => (
            true,
            format!("As an additional cost to cast this spell, you may collect evidence {n}."),
        ),
        CastingOption::Additional { cost, parts } => (true, additional_line(ctx, cost, parts)),
        CastingOption::Buyback(cost) => (true, format!("Buyback {}", mana_text(cost))),
        CastingOption::BuybackParts { cost, parts } => (
            true,
            format!("Buyback\u{2014}{}.", dashed_cost(ctx, cost, parts)),
        ),
        CastingOption::Entwine { cost, parts } => (
            false,
            if parts.is_empty() {
                format!("Entwine {}", mana_text(cost))
            } else {
                format!("Entwine\u{2014}{}", dashed_cost(ctx, cost, parts))
            },
        ),
        CastingOption::AdditionalForFlash { cost, parts } => (true, flash_line(ctx, cost, parts)),
        CastingOption::FlashUntilCleanup => (
            true,
            "You may cast this spell as though it had flash. If you cast it any time a sorcery \
             couldn't have been cast, the controller of the permanent it becomes sacrifices it at \
             the beginning of the next cleanup step."
                .to_owned(),
        ),
        // Two of them share a sentence ([`super::repeated`]); this is one alone.
        CastingOption::Repeated(cost) => (
            true,
            format!(
                "As an additional cost to cast this spell, you may pay {} any number of times.",
                mana_text(cost)
            ),
        ),
        CastingOption::Multikicker(cost) => (true, format!("Multikicker {}", mana_text(cost))),
        // Squad's line says its entering trigger too ([`crate::Ability::SQUAD`]).
        CastingOption::Squad(cost) => (true, format!("Squad {}", mana_text(cost))),
        CastingOption::SquadCost(cost) => (
            true,
            if cost.parts().is_empty() {
                format!("Squad {}", mana_text(cost.mana))
            } else {
                format!(
                    "Squad\u{2014}{}.",
                    dashed_cost(ctx, cost.mana, cost.parts())
                )
            },
        ),
        CastingOption::Aftermath => (true, "Aftermath".to_owned()),
        // The line of a way to cast the card from a graveyard, such as jump-start's, is the
        // last of the text, and the other keyed ways' the first.
        CastingOption::Keyed { keyword, cost } => (
            keyword.zone() != crate::Zone::Graveyard,
            keyed_line(ctx, keyword, &mana_text(cost)),
        ),
        // "Freerunning—Return a blue creature you control to its owner's hand."
        CastingOption::KeyedParts { keyword, parts } => {
            let cost = format!("\u{2014}{}.", dashed_cost(ctx, ManaCost::NONE, parts));
            (
                keyword.zone() != crate::Zone::Graveyard,
                keyed_line(ctx, keyword, &cost),
            )
        }
    };
    (line.0 == first).then_some(line.1)
}

/// A keyed way's line ([`CostKeyword`]) with its reminder text: "Surge {3}{U}{U} (You may cast
/// this spell for its surge cost if you or a teammate has cast another spell this turn.)",
/// "Jump-start (You may cast this card from your graveyard by discarding a card in addition
/// to paying its other costs. Then exile this card.)", "Prowl {2}{U} (You may cast this for its
/// prowl cost if you dealt combat damage to a player this turn with a Faerie or Rogue.)"
fn keyed_line(ctx: &Ctx, keyword: CostKeyword, cost: &str) -> String {
    let (name, reminder) = keyword.words();
    let mut reminder = reminder.replace("{cost}", cost);
    if reminder.contains("{types}") {
        reminder = reminder.replace("{types}", &own_creature_types(ctx));
    }
    if cost.starts_with('\u{2014}') {
        format!("{name}{cost} ({reminder})")
    } else if keyword.alternative() {
        format!("{name} {cost} ({reminder})")
    } else {
        format!("{name} ({reminder})")
    }
}

/// "a Goblin or Rogue": the creature types that the face prints.
fn own_creature_types(ctx: &Ctx) -> String {
    let printed = (ctx.face).map(|face| face.subtypes.read(&crate::Words::NONE));
    let types: Vec<String> = (printed.into_iter())
        .flat_map(crate::Subtypes::iter)
        .filter(|subtype| subtype.card_type().intersects(Types::CREATURE))
        .map(|subtype| subtype.name().to_owned())
        .collect();
    super::super::words::with_article(&list(&types, "or"))
}

/// "As an additional cost to cast this spell, you may waterbend {2}." or "you may pay {2}{R}."
/// ([`CastingOption::Additional`]).
fn additional_line(ctx: &mut Ctx, cost: ManaCost, parts: &'static [CostPart]) -> String {
    let whole = Cost::of(cost, parts);
    let mut actions = ctx.cost_actions(whole);
    if !cost.is_zero() {
        let bends = matches!(
            whole.measure(),
            Some(Measure::ForGeneric(_) | Measure::ForGenericX)
        );
        let verb = if bends { "waterbend" } else { "pay" };
        actions.insert(0, format!("{verb} {}", mana_text(cost)));
    }
    format!(
        "As an additional cost to cast this spell, you may {}.",
        list(&actions, "and")
    )
}

/// "You may cast this spell as though it had flash if you behold a Dragon as an additional cost
/// to cast it." or "if you pay {2} more to cast it." ([`CastingOption::AdditionalForFlash`]).
fn flash_line(ctx: &mut Ctx, cost: ManaCost, parts: &'static [CostPart]) -> String {
    const FLASH: &str = "You may cast this spell as though it had flash if you";
    if parts.is_empty() {
        return format!("{FLASH} pay {} more to cast it.", mana_text(cost));
    }
    if cost.is_zero()
        && let [CostPart::Chosen(vellum_card::CostAction::Tap, _)] = parts
    {
        // "By tapping three untapped creatures you control with flying in addition to ..."
        let costs = list(&ctx.cost_gerunds(Cost::of_parts(parts)), "and");
        return format!(
            "You may cast this spell as though it had flash by {costs} in addition to paying its \
             other costs."
        );
    }
    let mut actions = ctx.cost_actions(Cost::of_parts(parts));
    if !cost.is_zero() {
        actions.insert(0, format!("pay {}", mana_text(cost)));
    }
    format!(
        "{FLASH} {} as an additional cost to cast it.",
        list(&actions, "and")
    )
}

/// A keyword cost written after a dash, its mana first and each other part capitalized
/// after it: blitz's "{2}{B}{B}, Pay 2 life" ([CR 702.152a]).
///
/// [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
pub(in crate::render) fn dashed_cost(
    ctx: &mut Ctx,
    cost: ManaCost,
    parts: &'static [CostPart],
) -> String {
    let mut actions: Vec<String> = ctx
        .cost_actions(Cost::of_parts(parts))
        .iter()
        .map(|action| capitalized(action))
        .collect();
    if !cost.is_zero() {
        actions.insert(0, mana_text(cost));
    }
    actions.join(", ")
}

/// A reduced way's line ([`ReducingKeyword`]): harmonize's "Harmonize {5}{G}{U}{R}" with its
/// reminder text, emerge's "Emerge {5}{U}{U}" when it sacrifices a creature, and "Emerge from
/// artifact {5}{B}{B}" when it sacrifices a permanent of another quality, and offering's "Goblin
/// offering" ([CR 702.119b]):
/// "'Emerge from [quality] [cost]' means 'You may cast this spell by paying [cost] and
/// sacrificing a [quality] permanent rather than paying its mana cost'".
///
/// [CR 702.119b]: https://yawgatog.com/resources/magic-rules/#R702119b
fn reduced_line(
    ctx: &mut Ctx,
    keyword: ReducingKeyword,
    cost: ManaCost,
    parts: &'static [CostPart],
) -> String {
    let (name, reminder) = keyword.words();
    if let Some(reminder) = reminder {
        return format!("{name} {} ({reminder})", mana_text(cost));
    }
    match parts {
        [CostPart::Chosen(_, chosen)] if keyword == ReducingKeyword::Offering => {
            let quality = ctx
                .noun(chosen.filter, Kind::Permanent)
                .singular(Kind::Permanent);
            format!("{} {name}", capitalized(&quality))
        }
        [CostPart::Chosen(_, chosen)] if chosen.filter != Filter::Types(Types::CREATURE) => {
            let quality = ctx
                .noun(chosen.filter, Kind::Permanent)
                .singular(Kind::Permanent);
            format!("Emerge from {quality} {}", mana_text(cost))
        }
        _ => format!("Emerge {}", mana_text(cost)),
    }
}

/// "As an additional cost to cast this spell, you may sacrifice any number of nonland
/// permanents. This spell costs {1} less to cast for each permanent sacrificed this way."
/// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)).
fn reducing_sacrifice_line(ctx: &mut Ctx, filter: Filter, less: u8) -> String {
    let noun = ctx.noun(filter, Kind::Permanent);
    let sacrificed = format!("sacrifice any number of {}", noun.plural(Kind::Permanent));
    let each = format!("{} sacrificed", given_up(filter));
    reducing_line(&sacrificed, less, &each)
}

/// The objects that a spell's caster gives up any number of for a lower cost, as a prompt names
/// them: "white cards from your hand", "untapped creatures you control". None for permanents to
/// sacrifice, which the prompt names by their kind.
pub fn render_given_up(
    given: vellum_card::AnyNumber,
    words: &crate::words::Words,
) -> Option<String> {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(crate::ability::AbilityKind::Spell)
    };
    if matches!(given.action, vellum_card::CostAction::Exile)
        && given.zone == vellum_card::Zone::Graveyard
    {
        Some(ctx.cards_in_your_graveyard(given.filter))
    } else if matches!(given.action, vellum_card::CostAction::Exile) {
        Some(ctx.cards_in_your_hand(given.filter))
    } else if matches!(given.action, vellum_card::CostAction::Tap) {
        Some(ctx.untapped_you_control(given.filter))
    } else {
        None
    }
}

impl Ctx {
    fn cards_in_your_hand(&mut self, filter: Filter) -> String {
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        format!("{cards} from your hand")
    }

    fn cards_in_your_graveyard(&mut self, filter: Filter) -> String {
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        format!("{cards} from your graveyard")
    }

    fn untapped_you_control(&mut self, filter: Filter) -> String {
        let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!("untapped {permanents} you control")
    }
}

/// What a cost calls each permanent of `filter` that was given up for it.
fn given_up(filter: Filter) -> &'static str {
    if filter == Filter::Types(Types::CREATURE) {
        "creature"
    } else {
        "permanent"
    }
}

/// The line of a cost that its caster may `give` up any number of objects to reduce by `less`
/// for `each`: "exile any number of white cards from your hand", "card exiled".
fn reducing_line(give: &str, less: u8, each: &str) -> String {
    format!(
        "As an additional cost to cast this spell, you may {give}. This spell costs {{{less}}} \
         less to cast for each {each} this way."
    )
}

/// A cost for casting the card from a graveyard, with its reminder text: "Escape--{R}{R},
/// Exile four other cards from your graveyard.", "Flashback {2}{R}", "Flashback--Sacrifice
/// three creatures." A cost with parts that are not mana takes the dash, and one of mana
/// alone a space.
fn graveyard_line(ctx: &mut Ctx, option: CastingOption) -> String {
    let (keyword, reminder) = if matches!(
        option,
        CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
    ) {
        (
            "Flashback",
            "You may cast this card from your graveyard for its flashback cost. Then exile it.",
        )
    } else {
        (
            "Escape",
            "You may cast this card from your graveyard for its escape cost.",
        )
    };
    let (cost, parts) = (option.cost(), option.parts());
    let mana = mana_text(cost);
    let price = if parts.is_empty() {
        format!(" {mana}")
    } else {
        let mut actions = ctx.cost_actions(Cost::of_parts(parts));
        if let Some(first) = actions.first_mut() {
            *first = capitalized(first);
        }
        if !cost.is_zero() {
            actions.insert(0, mana);
        }
        format!("—{}.", actions.join(", "))
    };
    let min_x_note = match option {
        CastingOption::FlashbackMinX { min_x, .. } if min_x > 0 => {
            format!(
                " If you cast this spell this way, X can't be {}.",
                min_x - 1
            )
        }
        _ => String::new(),
    };
    format!("{keyword}{price}{min_x_note} ({reminder})")
}

/// "You may cast this card from your graveyard. If you do, it enters with a finality counter on
/// it." and Alien Symbiosis's "You may cast this card from your graveyard by discarding a card in
/// addition to paying its other costs." ([`CastingOption::FromGraveyard`]).
fn from_graveyard_line(
    ctx: &mut Ctx,
    only_if: Option<&'static crate::Condition>,
    parts: &'static [CostPart],
    enters_with: Option<CounterKind>,
) -> String {
    let mut line = "You may cast this card from your graveyard".to_owned();
    if let [CostPart::ManaForOthersInGraveyard(filter)] = parts {
        let payment = ctx.graveyard_payment(**filter);
        line = format!(
            "You may cast {} from your graveyard if you {payment}",
            ctx.this
        );
    } else if !parts.is_empty() {
        let costs = list(&ctx.cost_gerunds(Cost::of_parts(parts)), "and");
        line = format!("{line} by {costs} in addition to paying its other costs");
    }
    if let Some(condition) = only_if {
        line = format!("{line} if {}", ctx.condition(*condition));
    }
    line.push('.');
    if let Some(kind) = enters_with {
        let counter = with_article(&format!("{} counter", kind.name()));
        line = format!("{line} If you do, it enters with {counter} on it.");
    }
    line
}
