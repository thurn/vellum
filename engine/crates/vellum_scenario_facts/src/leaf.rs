//! Leaf effect facts for scenario dumps.

use serde_json::Value;
use vellum_card::{
    Amount, ChoiceEffect, DamageInstruction, Effect, Filter, Governed, KeepEffect, ManaGain,
    Objects, StackEffect,
};

use crate::costs::{self, mana_cost_facts};
use crate::names::{
    amount_value, announced_amount, objects_name, players_name, rule_fact, variant,
};
use crate::parts::{kept, take_fact};
use crate::{Instruction, Shape, arrival, mana_colors, pick_limit};

/// Where the cards a look leaves go, as the oracles' harnesses name it.
fn rest_name(rest: vellum_card::LibraryRest) -> String {
    if let vellum_card::LibraryRest::Bottom(order) = rest {
        variant(&order)
    } else {
        variant(&rest)
    }
}

/// Preserve the instruction names in dumps used by scenario exporters.
fn instruction_kind(effect: &Effect) -> String {
    match effect {
        Effect::ReturnTransformed { under: Some(_), .. } => "ReturnTransformedUnder".to_owned(),
        // A keyword-defined instruction by its keyword's name, as "Bolster".
        Effect::Keyword(keyword) => variant(&keyword.named()),
        // An instruction about the stack by its own name, as "Ward".
        Effect::OnStack(stack) => variant(stack),
        Effect::Choice(choice @ ChoiceEffect::SeparatePermanentsRandom { .. }) => variant(choice),
        Effect::Mana(instruction) => match instruction {
            ManaGain::Choice { .. } => "AddMana",
            ManaGain::OfKind { .. } => "AddManaOfKind",
            ManaGain::Product { .. } => "AddProduct",
            ManaGain::InAnyCombination { .. } => "AddManaInAnyCombination",
            ManaGain::InAnyCombinationOf(_) => "AddManaInAnyCombinationOf",
            ManaGain::KeptInColors(_) => "AddManaKeptInColors",
            ManaGain::RestrictedCombination { .. } => "AddRestrictedManaInAnyCombination",
            ManaGain::KeptRestrictedCombination { .. } => "AddKeptRestrictedManaInAnyCombination",
            ManaGain::OfOneColor { .. } => "AddManaOfOneColor",
            ManaGain::TwoColors(_) => "AddManaTwoColors",
            ManaGain::Kept { .. } => "AddManaKept",
            ManaGain::KeptRestricted { .. } => "AddManaKeptRestricted",
        }
        .to_owned(),
        Effect::Keep(instruction) => match instruction {
            KeepEffect::ByPower { .. } => "KeepByPowerSacrificeRest",
            KeepEffect::UpTo { .. } => "KeepUpToSacrificeRest",
            KeepEffect::Exactly { .. } => "KeepAndSacrificeRest",
            KeepEffect::ByType { .. } => "KeepByTypeSacrificeRest",
            KeepEffect::DestroyRestByType { .. } => "KeepByTypeDestroyRest",
        }
        .to_owned(),
        _ => variant(effect),
    }
}

/// An instruction with nothing inside it: its operands, and what its kind says besides.
pub(super) fn leaf(effect: &Effect, shape: &Shape) -> Instruction {
    let operands = effect.operands();
    let mut out = Instruction {
        player: operands.players.map(|p| players_name(p, shape)),
        others: operands.others.map(|p| players_name(p, shape)),
        objects: operands.objects.map(objects_name),
        count: operands.amount.map(amount_value),
        kind: instruction_kind(effect),
        may: shape.may,
        arrival: arrival::fact(effect),
        pick_limit: pick_limit::fact(effect),
        colors: mana_colors::fact(effect),
        ..Instruction::default()
    };
    match *effect {
        Effect::Choose {
            among,
            optional,
            hidden,
            prompt,
            ..
        } => {
            out.optional = optional;
            out.hidden = hidden;
            // A hidden pick of several cards, made one at a time ("up to two creature cards").
            if prompt.most > 1 {
                out.count = Some(Value::from(prompt.most));
            }
            if let Objects::All {
                zone: vellum_card::Zone::Exile,
                filter,
            } = among
            {
                let filters = match &filter {
                    Filter::All(filters) => filters,
                    filter => std::slice::from_ref(filter),
                };
                out.exile_counter = filters.iter().find_map(|filter| match filter {
                    Filter::WithCounter(Some(kind)) => Some(variant(kind)),
                    _ => None,
                });
            }
        }
        Effect::OnStack(StackEffect::ChangeTargets { how, .. }) => out.change = Some(variant(&how)),
        // Suspend plays the card it is on, which XMage asks about as it does of a cast, so it
        // says nothing here.
        Effect::MayCast { face, card, .. }
            if face != vellum_card::CastFace::Up
                && !(face == vellum_card::CastFace::Played && card == Objects::This) =>
        {
            out.cast_face = Some(variant(&face));
        }
        Effect::Dig {
            take,
            top,
            top_optional,
            rest,
            ..
        } => {
            out.take = Some(take_fact(take));
            out.top = (top > 0).then_some(top);
            out.optional = top_optional;
            out.rest = Some(rest_name(rest));
        }
        Effect::PutIntoLibrary {
            position: vellum_card::LibraryPosition::TopOwnerOrder,
            ..
        } => out.rest = Some("TopOwnerOrder".to_owned()),
        Effect::Search { found, .. } | Effect::SearchZones { found, .. } => {
            out.rest = Some(variant(&found));
        }
        // An optional payment names its mana and any other parts, like an unless cost.
        Effect::MayPay { cost, .. } if cost.parts().is_empty() => {
            out.cost = mana_cost_facts(cost.mana);
        }
        Effect::MayPayUpTo { cost, .. } | Effect::MayPayBoundedX { cost, .. } => {
            out.cost = mana_cost_facts(cost);
        }
        Effect::MayPayAnyTimes { cost, .. } => out.cost = mana_cost_facts(cost.mana),
        Effect::MayPay { cost, .. } => out.cost = costs::cost_facts(&cost),
        Effect::DealDamage { amount, .. }
        | Effect::Damage(
            DamageInstruction::DealDamageExcess { amount, .. }
            | DamageInstruction::PreventDamage {
                prevention: vellum_card::Prevention::NextAmount(&amount),
                ..
            },
        )
        | Effect::AddCounters { count: amount, .. } => {
            if let Amount::Divided { total, .. } = amount {
                out.divided = Some(match total {
                    vellum_card::DividedTotal::Fixed(total) => Value::from(total),
                    vellum_card::DividedTotal::X => Value::from("X"),
                    vellum_card::DividedTotal::Carried => Value::from("the carried amount"),
                    vellum_card::DividedTotal::Of(total)
                    | vellum_card::DividedTotal::UpTo(total) => announced_amount(total),
                });
            }
        }
        Effect::ChangeRule { rule, .. } => {
            out.rule = Some(rule_fact(&rule.what));
            if let Governed::BlocksIfAble { blockers, .. } = rule.what {
                out.objects = Some(objects_name(&blockers));
            }
        }
        _ => kept(effect, &mut out),
    }
    out
}
