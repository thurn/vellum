//! What a rule has happen in other players' steps, the ban on targeting cards in graveyards, and a
//! rule change said in one sentence with the replacement that goes with it.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::mana_text;
use crate::continuous::{Governed, RuleChange};
use crate::effect::{Effect, Players};

impl Ctx {
    /// "Each player chooses artifact, creature, or land during their untap step. That player can
    /// untap only permanents of the chosen type this step."
    pub(in crate::render) fn untaps_one_type(
        &mut self,
        rule: &RuleChange,
        types: &[crate::Types],
    ) -> String {
        let nouns: Vec<String> = (types.iter())
            .map(|&one| {
                let noun = self.noun(crate::Filter::Types(one), Kind::Permanent);
                noun.singular(Kind::Permanent)
            })
            .collect();
        let choice = super::super::words::list(&nouns, "or");
        let whose = if rule.players == Players::You {
            "your"
        } else {
            "their"
        };
        let chooses = self.clause(rule.players, ("choose", "chooses"), |_| choice);
        format!(
            "{chooses} during {whose} untap step. That player can untap only permanents of the \
             chosen type this step"
        )
    }

    /// "You may play lands and cast spells from other players' graveyards this turn as though those
    /// cards were in your graveyard" ([`Governed::PlayOtherGraveyardsAsYours`]), with "this
    /// turn" for a resolving effect.
    pub(in crate::render) fn other_graveyards(
        &mut self,
        rule: &RuleChange,
        this_turn: bool,
    ) -> String {
        let (who, whose) = (self.player(rule.players), self.possessive(rule.players));
        let when = if this_turn { " this turn" } else { "" };
        format!(
            "{who} may play lands and cast spells from other players' graveyards{when} as though \
             those cards were in {whose} graveyard"
        )
    }

    /// "You may cast spells from your graveyard this turn, and if a card would be put into
    /// your graveyard from anywhere this turn, exile it instead": a rule change and the
    /// replacement that goes with it are one sentence.
    pub(in crate::render) fn change_and_replacement(
        &mut self,
        effects: &[Effect],
    ) -> Option<String> {
        if let Some(clause) = self.attacks_or_blocks(effects) {
            return Some(clause);
        }
        if let Some(clause) = self.blocks_as_chosen(effects) {
            return Some(clause);
        }
        let [
            change @ Effect::ChangeRule { duration, .. },
            replacement @ Effect::ReplaceUntil {
                duration: replaced_for,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let change = self.effect(change).join(" ");
        let mut replacement = self.effect(replacement).join(" ");
        // "Until your next turn, you may cast creature spells as though they had flash, and each
        // creature you control enters with ...": how long both last is said once.
        let prefix = self.duration_prefix(*duration);
        if duration == replaced_for
            && change.starts_with(&prefix)
            && let Some(rest) = replacement.strip_prefix(&prefix)
        {
            replacement = rest.to_owned();
        }
        Some(format!("{change}, and {replacement}"))
    }

    /// "Untap this artifact during each other player's untap step." and "You draw a card during
    /// each opponent's draw step."
    pub(super) fn in_others_steps(&mut self, what: Governed) -> String {
        if let Governed::DrawDuringDrawStepOf(players) = what {
            let whose = self.possessive(players);
            return format!("you draw a card during {whose} draw step");
        }
        let Governed::UntapDuringUntapStepOf { objects, players } = what else {
            unreachable!("a rule about other players' steps");
        };
        let whose = if players == Players::EachOpponent {
            "each other player's".to_owned()
        } else {
            self.possessive(players)
        };
        let objects = self.counted_objects(objects);
        format!("untap {objects} during {whose} untap step")
    }
}

/// "Cards in graveyards can't be the targets of spells or abilities.", with "your opponents control"
/// where it doesn't stop every player's.
pub(super) fn no_graveyard_targets(players: Players) -> String {
    let whose = if players == Players::EachPlayer {
        ""
    } else {
        " your opponents control"
    };
    format!("cards in graveyards can't be the targets of spells or abilities{whose}")
}

/// "Players and permanents can't be the targets of spells or activated abilities"
/// ([`Governed::TargetWithSpellsOrActivated`]), of every player's or of those `who` control.
pub(super) fn untargetable_but_by_triggers(players: Players, who: &str) -> String {
    let whose = if players == Players::EachPlayer {
        String::new()
    } else {
        format!(" {who} control")
    };
    format!("players and permanents can't be the targets of spells or activated abilities{whose}")
}

/// "You may pay [cost] to end this effect" ([`Governed::EndedFor`]).
pub(in crate::render) fn paid_to_end(rule: &RuleChange) -> String {
    let Governed::EndedFor(cost) = rule.what else {
        return "you may end this effect".to_owned();
    };
    format!("you may pay {} to end this effect", mana_text(cost))
}

/// "Players can't search libraries.", and what a player who ignores an effect is under, which no
/// card says of a rule change by itself.
pub(super) fn search_ban(rule: &RuleChange, who: &str) -> String {
    match (rule.what, rule.players) {
        (Governed::Ignored, _) => format!("{who} ignore this effect"),
        (Governed::EndedFor(_), _) => paid_to_end(rule),
        (Governed::ControlSearchAndExileFound, Players::EachOpponent) => {
            "you control your opponents while they're searching their libraries.\n\
             While an opponent is searching their library, they exile each card they find. \
             You may play those cards for as long as they remain exiled, and you may spend mana \
             as though it were mana of any color to cast them"
                .to_owned()
        }
        (Governed::ControlSearchAndExileFound, _) => format!(
            "you control {who} while they're searching their libraries.\n\
             While they're searching their library, they exile each card they find. \
             You may play those cards for as long as they remain exiled, and you may spend mana \
             as though it were mana of any color to cast them"
        ),
        (_, Players::EachPlayer) => "players can't search libraries".to_owned(),
        _ => format!("{who} can't search libraries"),
    }
}

/// Renders opponent-controlled rule restrictions and hexproof bypasses.
#[allow(clippy::too_many_lines, reason = "one arm per rule change")]
pub(super) fn opponent_rule(ctx: &mut Ctx, what: Governed) -> String {
    match what {
        Governed::CantSearchLibraryByOpponents => {
            "spells and abilities your opponents control can't cause their controller to search \
             their library"
                .to_owned()
        }
        Governed::CantCauseDiscardOrSacrifice => {
            "spells and abilities your opponents control can't cause you to discard cards or \
             sacrifice permanents"
                .to_owned()
        }
        Governed::CantCauseSacrifice => {
            "spells and abilities your opponents control can't cause you to sacrifice permanents"
                .to_owned()
        }
        Governed::ProtectTokensFromOwnTriggers => {
            "triggered abilities you control can't cause you to sacrifice or exile creature tokens \
             you control"
                .to_owned()
        }
        // "Creatures your opponents control can be the targets of spells and abilities as though
        // they didn't have hexproof."
        Governed::IgnoreHexproof(objects) => {
            format!(
                "{} can be the targets of spells and abilities as though they didn't have hexproof",
                ctx.group(objects)
            )
        }
        // The player is named by the effect that starts it ([`Ctx::change_rule`]).
        Governed::IgnoreShroud(objects) => {
            format!(
                "{} can be the target of spells and abilities as though it didn't have shroud",
                ctx.objects(objects)
            )
        }
        Governed::BecomeEnchanted(objects) => {
            format!("{} can't be enchanted", ctx.group(objects))
        }
        // "Other players can't gain control of them."
        Governed::GainControl(objects) => {
            format!("other players can't gain control of {}", ctx.group(objects))
        }
        Governed::IgnoreOpponentHexproofFor(filter) => {
            let kind = Kind::Permanent;
            format!(
                "your opponents and {} your opponents control with hexproof can be the targets of \
                 spells and abilities you control as though they didn't have hexproof",
                ctx.noun(filter, kind).plural(kind)
            )
        }
        Governed::IgnoreOpponentHexproof => {
            "your opponents and permanents your opponents control with hexproof can be the \
             targets of spells and abilities you control as though they didn't have hexproof"
                .to_owned()
        }
        Governed::CantBeTargetedByOpponents(objects) => {
            let targets = targets(ctx, objects);
            // Permanents by themselves are on the battlefield without saying so.
            let alone = matches!(
                objects,
                crate::effect::Objects::All {
                    zone: crate::Zone::Battlefield,
                    ..
                }
            );
            let who = if alone {
                ctx.group(objects)
            } else {
                targeted_zones(ctx, objects)
            };
            format!("{who} can't be the {targets} of spells or abilities your opponents control")
        }
        Governed::CantBeTargetedByOpponentsSpells { objects, spells } => {
            let targets = targets(ctx, objects);
            let kind = Kind::Spell;
            let spells = ctx.noun(spells, kind).plural(kind);
            format!(
                "{} can't be the {targets} of {spells} your opponents control",
                ctx.group(objects)
            )
        }
        Governed::CantBeTargetedByOnly(objects, only) => {
            let targets = targets(ctx, objects);
            let only = ctx.noun(*only, Kind::Permanent).plural(Kind::Permanent);
            format!(
                "{} can't be the {targets} of spells that can target only {only} or of abilities that can target only {only}",
                ctx.group(objects)
            )
        }
        Governed::CantBeTargetedBySpells { objects, spells } => {
            let targets = targets(ctx, objects);
            let spells = ctx.noun(spells, Kind::Spell).plural(Kind::Spell);
            format!("{} can't be the {targets} of {spells}", ctx.group(objects))
        }
        Governed::CantBeTargetedByOpponentsAbilities { objects, sources } => {
            let targets = targets(ctx, objects);
            let sources = ctx.noun(sources, Kind::Source).plural(Kind::Source);
            format!(
                "{} can't be the {targets} of abilities from {sources} your opponents control",
                ctx.group(objects)
            )
        }
        Governed::CantBeTargetedByAbilities { objects, sources } => {
            let targets = targets(ctx, objects);
            let sources = ctx.noun(*sources, Kind::Source).plural(Kind::Source);
            format!(
                "{} can't be the {targets} of abilities from {sources}",
                ctx.group(objects)
            )
        }
        // "This creature can't be the target of nongreen spells or abilities from nongreen
        // sources."
        Governed::TargetedBySource(objects, sources) => {
            let targets = targets(ctx, objects);
            let spells = ctx.noun(sources, Kind::Spell).plural(Kind::Spell);
            let sources = ctx.noun(sources, Kind::Source).plural(Kind::Source);
            format!(
                "{} can't be the {targets} of {spells} or abilities from {sources}",
                ctx.group(objects)
            )
        }
        _ => unreachable!("an opponent rule change"),
    }
}

/// "The target" of one permanent, "the targets" of several.
fn targets(ctx: &Ctx, objects: crate::effect::Objects) -> &'static str {
    if ctx.is_plural(objects) {
        "targets"
    } else {
        "target"
    }
}

/// "[This token] can't be sacrificed", or "you can't sacrifice [permanents]" of those you control,
/// since only a permanent's controller sacrifices it.
pub(super) fn cant_be_sacrificed(ctx: &mut Ctx, objects: crate::effect::Objects) -> String {
    // Of what an effect has just acted on, its controller alone is stopped.
    if objects == crate::effect::Objects::Those {
        return "you can't sacrifice those creatures".to_owned();
    }
    let what = ctx.group(objects);
    if let Some(yours) = what.strip_suffix(" you control") {
        format!("you can't sacrifice {yours}")
    } else {
        format!("{what} can't be sacrificed")
    }
}

/// "[This creature] can't be the target of abilities your opponents control.", with whose
/// abilities left out where it stops every player's.
pub(super) fn untargetable_by_abilities(
    ctx: &mut Ctx,
    players: Players,
    objects: crate::effect::Objects,
) -> String {
    let targets = if ctx.is_plural(objects) {
        "targets"
    } else {
        "target"
    };
    let whose = if players == Players::EachPlayer {
        ""
    } else if players == Players::You {
        " you control"
    } else {
        " your opponents control"
    };
    format!(
        "{} can't be the {targets} of abilities{whose}",
        ctx.group(objects)
    )
}

/// "While an opponent is choosing targets as part of casting a spell they control or activating an
/// ability they control, that player must choose at least one [object] on the battlefield if able"
/// ([`Governed::MustTarget`]).
pub(super) fn must_target(
    ctx: &mut Ctx,
    players: Players,
    objects: crate::effect::Objects,
) -> String {
    let (chooser, they, who) = if players == Players::You {
        ("you're", "you", "you")
    } else if players == Players::EachPlayer {
        ("a player is", "they", "that player")
    } else {
        ("an opponent is", "they", "that player")
    };
    let one = if let crate::effect::Objects::All { filter, .. } = objects {
        ctx.noun(filter, Kind::Permanent).singular(Kind::Permanent)
    } else {
        ctx.group(objects)
    };
    format!(
        "while {chooser} choosing targets as part of casting a spell {they} control or activating \
         an ability {they} control, {who} must choose at least one {one} on the battlefield if able"
    )
}

fn targeted_zones(ctx: &mut Ctx, objects: crate::effect::Objects) -> String {
    match objects {
        crate::effect::Objects::And(one, other) => {
            format!(
                "{} and {}",
                targeted_zones(ctx, *one),
                targeted_zones(ctx, *other)
            )
        }
        crate::effect::Objects::All {
            zone: crate::Zone::Battlefield,
            filter,
        } => format!(
            "{} on the battlefield",
            ctx.group(crate::effect::Objects::All {
                zone: crate::Zone::Battlefield,
                filter,
            })
        ),
        crate::effect::Objects::All {
            zone: crate::Zone::Graveyard,
            filter: crate::filter::Filter::Types(crate::characteristics::Types::LAND),
        } => "land cards in graveyards".to_owned(),
        crate::effect::Objects::All {
            zone: crate::Zone::Graveyard,
            filter,
        } => format!(
            "{} in graveyards",
            ctx.group(crate::effect::Objects::All {
                zone: crate::Zone::Graveyard,
                filter,
            })
        ),
        other => ctx.objects(other),
    }
}

/// "Your opponents can't play land cards from graveyards." / "You may play lands from your
/// graveyard."
pub(super) fn play_lands_from(
    ctx: &mut Ctx,
    who: &str,
    rule: &crate::continuous::RuleChange,
    zone: crate::Zone,
) -> String {
    if rule.when == crate::When::Never {
        let who = match rule.players {
            Players::EachOpponent => "your opponents",
            Players::EachPlayer => "players",
            _ => "you",
        };
        let where_ = match zone {
            crate::Zone::Graveyard => "graveyards",
            crate::Zone::Exile => "exile",
            _ => "that zone",
        };
        return format!("{who} can't play land cards from {where_}");
    }
    let lands = ctx.played_lands(rule.what);
    let place = match zone {
        crate::Zone::Exile => "exile".to_owned(),
        crate::Zone::Library => {
            format!("the top of {} library", ctx.possessive(rule.players))
        }
        crate::Zone::Hand
        | crate::Zone::Battlefield
        | crate::Zone::Graveyard
        | crate::Zone::Stack
        | crate::Zone::Nowhere
        | crate::Zone::Merged
        | crate::Zone::Outside
        | crate::Zone::Ante
        | crate::Zone::Command => format!(
            "{} {}",
            ctx.possessive(rule.players),
            super::super::filters::zone_name(zone)
        ),
    };
    format!("{who} may play {lands} from {place}")
}
