//! The lines of blitz, echo and a permission to cast a card using one named casting option,
//! which follows that option's line.

use super::super::card::dashed_cost;
use super::super::words::capitalized;
use super::{Ability, Ctx, mana_text};
use crate::characteristics::Types;
use crate::cost::{CastingOption, CostPart, OptionKind, ReducingKeyword, RewritingKeyword};
use crate::definition::Face;
use crate::ids::Zone;
use crate::mana::ManaCost;

/// Blitz's keyword line ([CR 702.152a]), the last line of the text, with Oracle's reminder
/// text, which also says what its abilities do ([`Ability::blitz`],
/// [`Ability::BLITZ_DRAW`]): "Blitz {2}{R}" for a cost of mana alone, and "Blitz—{2}{B}{B},
/// Pay 2 life." for any other, as a sentence.
///
/// [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
pub(in crate::render) fn blitz_line(
    ctx: &mut Ctx,
    cost: ManaCost,
    parts: &'static [CostPart],
) -> String {
    let keyword = if parts.is_empty() {
        format!("Blitz {}", mana_text(cost))
    } else {
        format!("Blitz\u{2014}{}.", dashed_cost(ctx, cost, parts))
    };
    format!(
        "{keyword} (If you cast this spell for its blitz cost, it gains haste and \"When this \
         creature dies, draw a card.\" Sacrifice it at the beginning of the next end step.)"
    )
}

/// Warp's keyword line ([CR 702.185a]) with Oracle's reminder text: "Warp {1}{R}" for a cost of
/// mana alone, and "Warp—{B}, Pay 2 life." for any other, as a sentence. A card that may also be
/// cast this way from its owner's graveyard says so in the reminder ([`Ability::cast_self_using`]).
///
/// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
pub(in crate::render) fn warp_line(
    ctx: &mut Ctx,
    types: Types,
    cost: ManaCost,
    parts: &'static [CostPart],
) -> String {
    let permanent = if types.contains(Types::CREATURE) {
        "creature"
    } else if types.contains(Types::ENCHANTMENT) {
        "enchantment"
    } else {
        "permanent"
    };
    let keyword = if parts.is_empty() {
        format!("Warp {}", mana_text(cost))
    } else {
        format!("Warp\u{2014}{}.", dashed_cost(ctx, cost, parts))
    };
    let from_graveyard = ctx
        .face
        .is_some_and(|face| face.casts_self_using(Zone::Graveyard, OptionKind::Warp));
    let (zones, exile) = if from_graveyard {
        ("hand or graveyard", "If you do, exile")
    } else {
        ("hand", "Exile")
    };
    format!(
        "{keyword} (You may cast this card from your {zones} for its warp cost. {exile} this \
         {permanent} at the beginning of the next end step, then you may cast it from exile on a \
         later turn.)"
    )
}

/// Echo's whole ability ([CR 702.30a]), with Oracle's reminder text where `reminder` asks.
///
/// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
pub(super) fn echo_line(ctx: &mut Ctx, ability: &Ability, reminder: bool) -> String {
    let cost = ability.cost();
    let keyword = if cost.parts().is_empty() {
        format!("Echo {}", mana_text(cost.mana))
    } else if let [CostPart::GenericFor(amount)] = cost.parts()
        && cost.mana.is_zero()
    {
        format!(
            "{} has echo {}.",
            capitalized(&ctx.this_word()),
            ctx.generic_for(**amount)
        )
    } else {
        format!("Echo\u{2014}{}.", dashed_cost(ctx, cost.mana, cost.parts()))
    };
    if !reminder {
        return keyword;
    }
    format!(
        "{keyword} (At the beginning of your upkeep, if this came under your control since the \
         beginning of your last upkeep, sacrifice it unless you pay its echo cost.)"
    )
}

/// "you may cast this card from your graveyard using its blitz ability"
/// ([`Ability::cast_self_using`]).
pub(in crate::render) fn cast_self_using(zone: Zone, option: OptionKind) -> String {
    let from = if zone == Zone::Exile {
        "exile".to_owned()
    } else {
        format!("your {}", super::super::filters::zone_name(zone))
    };
    format!(
        "you may cast this card from {from} using its {} ability",
        keyword(option)
    )
}

/// The lines of `face`'s permissions to cast its card using `option`, printed right after that
/// option's own line: "You may cast this card from your graveyard using its blitz ability."
pub(in crate::render) fn permissions_using(
    face: &Face,
    option: CastingOption,
) -> impl Iterator<Item = String> + '_ {
    let kind = option.option_kind();
    face.abilities.iter().filter_map(move |ability| {
        let (zone, using) = ability.self_cast_using()?;
        (using == kind).then(|| format!("{}.", capitalized(&cast_self_using(zone, using))))
    })
}

/// The keyword that names a casting option, as rules text says it in lowercase.
const fn keyword(option: OptionKind) -> &'static str {
    match option {
        OptionKind::Kicker => "kicker",
        OptionKind::StickerKicker => "sticker kicker",
        OptionKind::Offspring => "offspring",
        OptionKind::Awaken => "awaken",
        OptionKind::Impending => "impending",
        OptionKind::Rewritten(RewritingKeyword::Overload) => "overload",
        OptionKind::Rewritten(RewritingKeyword::Cleave) => "cleave",
        OptionKind::Evoke => "evoke",
        OptionKind::Alternative => "alternative cost",
        OptionKind::Escape => "escape",
        OptionKind::Mutate => "mutate",
        OptionKind::Morph => "morph",
        OptionKind::Megamorph => "megamorph",
        OptionKind::Disguise => "disguise",
        OptionKind::Fuse => "fuse",
        OptionKind::Prototype => "prototype",
        OptionKind::Dash => "dash",
        OptionKind::Warp => "warp",
        OptionKind::Miracle => "miracle",
        OptionKind::Flashback => "flashback",
        OptionKind::Replicate => "replicate",
        OptionKind::ReducingSacrifice | OptionKind::OptionalSacrificeMany => "sacrifice",
        OptionKind::ReducingExileFromHand
        | OptionKind::ReducingExileFromGraveyard
        | OptionKind::FromExile => "exile",
        OptionKind::ReducingTap => "tap",
        OptionKind::Assist => "assist",
        OptionKind::RemoveCountersForReduction => "remove counters",
        OptionKind::Madness => "madness",
        OptionKind::Foretell => "foretell",
        OptionKind::Blitz => "blitz",
        OptionKind::Reduced(keyword) => match keyword {
            ReducingKeyword::Emerge => "emerge",
            ReducingKeyword::Harmonize => "harmonize",
            ReducingKeyword::Offering => "offering",
        },
        OptionKind::Bestow => "bestow",
        OptionKind::Disturb => "disturb",
        OptionKind::MoreThanMeetsTheEye => "More Than Meets the Eye",
        OptionKind::Retrace => "retrace",
        OptionKind::FromGraveyard => "graveyard",
        OptionKind::Bargain => "bargain",
        OptionKind::Casualty => "casualty",
        OptionKind::Buyback => "buyback",
        OptionKind::Entwine => "entwine",
        OptionKind::Multikicker => "multikicker",
        OptionKind::Repeated => "additional",
        OptionKind::Squad => "squad",
        OptionKind::Conspire => "conspire",
        OptionKind::Evidence => "evidence",
        OptionKind::Teamwork => "teamwork",
        OptionKind::Additional | OptionKind::AdditionalForFlash | OptionKind::FlashUntilCleanup => {
            "additional cost"
        }
        OptionKind::Aftermath => "aftermath",
        OptionKind::Gift => "gift",
        OptionKind::Keyed(keyword) => match keyword {
            crate::CostKeyword::Spectacle => "spectacle",
            crate::CostKeyword::Surge => "surge",
            crate::CostKeyword::WebSlinging => "web-slinging",
            crate::CostKeyword::Sneak => "sneak",
            crate::CostKeyword::JumpStart => "jump-start",
            crate::CostKeyword::Mayhem => "mayhem",
            crate::CostKeyword::Freerunning => "freerunning",
            crate::CostKeyword::Prowl => "prowl",
            crate::CostKeyword::BeamMeUp { .. } => "beam me up",
        },
    }
}
