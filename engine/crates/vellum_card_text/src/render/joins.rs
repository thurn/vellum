//! Which instructions Oracle text joins into one sentence: with ", then" or with "and".

use super::Ctx;
use super::clauses::subject_of;
use super::filters::Kind;
use super::words::list;
use crate::effect::{Amount, Arrival, Effect, KeywordEffect, Objects, Players, Tally};
use crate::{Duration, Governed, RuleChange, When};
use crate::{Keywords, Modification, SpecIx, TargetSpec};

impl Ctx {
    /// Joins a target player's sacrifice, discard and life loss, or the controller's draw
    /// and the life change or opponent draws that follow. A shared subject is said once.
    pub(super) fn join_player_instructions(
        &mut self,
        previous: Option<&Effect>,
        effects: &[Effect],
    ) -> Option<(String, usize)> {
        if self.may || super::clauses::pairs::draws_kept_on_top(effects) {
            return None;
        }
        if let Some(clause) = self.you_and_target_draw(effects) {
            return Some((clause, 2));
        }
        let (first, rest) = match effects {
            [
                sacrifice @ Effect::SacrificeChosen {
                    player: Players::Target(_),
                    ..
                },
                discard @ Effect::Discard { .. },
                lose @ Effect::LoseLife { .. },
                ..,
            ] if subject_of(sacrifice) == subject_of(discard)
                && subject_of(sacrifice) == subject_of(lose) =>
            {
                (sacrifice, &effects[1..3])
            }
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    ..
                },
                Effect::GainLife {
                    player: Players::You,
                    ..
                },
                ..,
            ] => (draw, &effects[1..2]),
            // In "Scry 2, then draw two cards. You lose 2 life.", the draw already
            // belongs to the preceding instruction's sentence.
            [
                draw @ Effect::Draw {
                    player: Players::You,
                    ..
                },
                Effect::LoseLife {
                    player: Players::You,
                    ..
                }
                | Effect::Draw {
                    player: Players::EachOpponent,
                    ..
                },
            ] if previous.is_none_or(|before| !joined_by_then(before, draw)) => {
                (draw, &effects[1..])
            }
            _ => return None,
        };
        self.state_you = subject_of(first) == Some(Players::You);
        let mut parts = self.effect(first);
        for effect in rest {
            self.continued = subject_of(first) == subject_of(effect)
                && !(self.names_you() && subject_of(effect) == Some(Players::You));
            parts.extend(self.effect(effect));
        }
        Some((list(&parts, "and"), 1 + rest.len()))
    }

    /// "You and target opponent each draw two cards": the same number for both, more than one.
    fn you_and_target_draw(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(yours),
            },
            Effect::Draw {
                player: other @ Players::Target(_),
                count: Amount::Fixed(theirs),
            },
            ..,
        ] = effects
        else {
            return None;
        };
        if yours != theirs || *yours < 2 {
            return None;
        }
        let other = self.player(*other);
        let cards = super::words::number(*yours);
        Some(format!("you and {other} each draw {cards} cards"))
    }

    /// "You may cast spells from your graveyard this turn, and if a card would be put into
    /// your graveyard from anywhere this turn, exile it instead": a rule change and the
    /// replacement that goes with it are one sentence.
    pub(super) fn change_and_replacement(&mut self, effects: &[Effect]) -> Option<String> {
        if let Some(clause) = self.attacks_or_blocks(effects) {
            return Some(clause);
        }
        let [
            change @ Effect::ChangeRule { .. },
            replacement @ Effect::ReplaceUntil { .. },
        ] = effects
        else {
            return None;
        };
        let change = self.effect(change).join(" ");
        let replacement = self.effect(replacement).join(" ");
        Some(format!("{change}, and {replacement}"))
    }

    /// "Add {W}{U}{B}{R}{G}": one addition of mana of each of several kinds is said as one.
    pub(super) fn add_each_kind(&mut self, effects: &[Effect]) -> Option<String> {
        if effects.len() < 2 {
            return None;
        }
        if let Some(restricted) = self.add_restricted_kinds(effects) {
            return Some(restricted);
        }
        let mut mana = String::new();
        for effect in effects {
            let &Effect::AddManaOfKind {
                player: Players::You,
                kind,
                amount: Amount::Fixed(n),
                spent_only: None,
            } = effect
            else {
                return None;
            };
            mana.push_str(&super::words::symbol(kind).repeat(usize::from(n)));
        }
        Some(self.clause(Players::You, ("add", "adds"), |_| mana))
    }

    /// Joins "put a counter on this creature and draw a card" as a complete instruction.
    /// In a longer sequence, the draw may begin its own sentence, as in "Draw a card, then
    /// discard a card."
    pub(super) fn self_counter_and_draw(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            counter @ Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(1),
                ..
            },
            draw @ Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
        ] = effects
        else {
            return None;
        };
        let counter = self.effect(counter).join(" ");
        let draw = self.effect(draw).join(" ");
        Some(format!("{counter} and {draw}"))
    }

    /// Joins a control change, untap and haste grant for one target creature, in a triggered
    /// ability. A spell says them as three sentences.
    pub(super) fn control_and_haste(&mut self, effects: &[Effect]) -> Option<String> {
        self.trigger?;
        let [
            gain @ Effect::Modify {
                objects: Objects::Target(spec),
                modifications: [Modification::Control],
                ..
            },
            Effect::Untap(untapped),
            grant @ Effect::Modify {
                objects: granted,
                modifications: [Modification::AddKeywords(Keywords::HASTE)],
                ..
            },
        ] = effects
        else {
            return None;
        };
        if *untapped != Objects::Target(*spec)
            || *untapped != *granted
            || self.targets.get(spec.index()) != Some(&TargetSpec::creature())
        {
            return None;
        }
        let gain = self.effect(gain).join(" ");
        let grant = self.effect(grant).join(" ");
        Some(format!("{gain}, untap that creature, and {grant}"))
    }
}

impl Ctx {
    /// "Transform this enchantment, then attach it to a creature you control", whose host is
    /// chosen as the ability resolves.
    pub(super) fn transform_and_attach(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            transform @ Effect::Transform(Objects::This),
            Effect::Choose {
                player: Players::You,
                among: Objects::All { filter, .. },
                optional: false,
                ..
            },
            Effect::Attach {
                objects: Objects::This,
                to: Objects::Those,
            },
        ] = effects
        else {
            return None;
        };
        let transform = self.effect(transform).join(" ");
        let host = self
            .noun(*filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        Some(format!("{transform}, then attach it to {host}"))
    }
}

impl Ctx {
    /// The lead-in when an instruction names a target before any earlier instruction did:
    /// "choose up to one target creature you don't control with flying. This creature gets
    /// +X/+0 until end of turn, then you may have it fight that creature". Oracle text says a
    /// target in a "choose" clause when the first instruction is about something else, as
    /// Kraul Harpooner's and Subtlety's do. Only a later fight needs it, because a fight says
    /// "that creature"; any other instruction names its own target ("Damage can't be prevented
    /// this turn. Stomp deals 2 damage to any target"). `None` when the first instruction names
    /// the ability's first target, or no later fight does.
    pub(super) fn choose_unmentioned_target(&mut self, effects: &[Effect]) -> Option<String> {
        let first = SpecIx::new(0);
        let [before, after @ ..] = effects else {
            return None;
        };
        if self.mentioned.first() != Some(&false)
            || names_target(before, first)
            || !after.iter().any(|effect| fights_target(effect, first))
        {
            return None;
        }
        self.target(first).map(|phrase| format!("choose {phrase}"))
    }
}

/// Whether `effect`, or an instruction inside it that is optional, is a fight with the target `ix`.
fn fights_target(effect: &Effect, ix: SpecIx) -> bool {
    if let Effect::May { effect, .. } = effect {
        return fights_target(effect, ix);
    }
    if let Effect::Sequence(effects) = effect {
        return effects.iter().any(|effect| fights_target(effect, ix));
    }
    matches!(effect, Effect::Fight(_, Objects::Target(n)) if *n == ix)
}

/// Whether `effect`, or an instruction inside it that is optional, acts on the target `ix`.
fn names_target(effect: &Effect, ix: SpecIx) -> bool {
    if let Effect::May { effect, .. } = effect {
        return names_target(effect, ix);
    }
    if let Effect::Sequence(effects) = effect {
        return effects.iter().any(|effect| names_target(effect, ix));
    }
    let operands = effect.operands();
    [operands.objects, operands.to]
        .into_iter()
        .flatten()
        .any(|objects| *objects == Objects::Target(ix))
}

impl Ctx {
    /// Joins creating one token, giving it haste and requiring it to attack, as Legion Warboss
    /// and Goblin Rabblemaster say: "Create a 1/1 red Goblin creature token. That token gains
    /// haste until end of turn and attacks this combat if able."
    pub(super) fn token_hastes_and_attacks(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            create @ Effect::CreateTokens {
                count: Amount::Fixed(1),
                ..
            },
            Effect::Modify {
                objects: Objects::Those,
                modifications: [Modification::AddKeywords(Keywords::HASTE)],
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::MustAttack(Objects::Those),
                        when: When::AsUsual,
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        let create = self.effect(create).join(" ");
        Some(format!(
            "{create}. that token gains haste until end of turn and attacks this combat if able"
        ))
    }
}

impl Ctx {
    /// "Create a 1/1 red Goblin creature token. That token attacks this combat if able."
    pub(super) fn token_attacks_this_combat(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            create @ Effect::CreateTokens {
                count: Amount::Fixed(1),
                ..
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::MustAttack(Objects::Those),
                        when: When::AsUsual,
                        ..
                    },
                duration: Duration::EndOfCombat,
            },
        ] = effects
        else {
            return None;
        };
        let create = self.effect(create).join(" ");
        Some(format!("{create}. that token attacks this combat if able"))
    }
}

impl Ctx {
    /// Joins tapping several targets and putting counters on them: "tap up to that many target
    /// creatures and put a stun counter on each of them", as Seasoned Cryomancer says. One
    /// target keeps two sentences, as Kaito, Bane of Nightmares's "Tap target creature. Put two
    /// stun counters on it."
    pub(super) fn tap_and_counters(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            tap @ Effect::Tap(Objects::Target(spec)),
            Effect::AddCounters {
                objects: Objects::Target(on),
                kind,
                count,
            },
        ] = effects
        else {
            return None;
        };
        if on != spec || !self.targets.get(spec.index()).is_some_and(|t| t.several()) {
            return None;
        }
        let tap = self.effect(tap).join(" ");
        let name = kind.name();
        let counters = self.count_of(
            *count,
            &format!("{name} counter"),
            &format!("{name} counters"),
        );
        Some(format!("{tap} and put {counters} on each of them"))
    }

    /// "Tap that creature and it doesn't untap during its controller's next untap step": a tap
    /// and a skipped untap of the one object a trigger names (Kashi-Tribe Warriors, Kashi-Tribe
    /// Elite). A target is said in two sentences instead ("Tap target permanent. It doesn't
    /// untap ...", Frost Titan), which [`Ctx::skip_next_untap`] writes.
    pub(super) fn tap_and_freeze(&mut self, effects: &[Effect]) -> Option<String> {
        let [tap @ Effect::Tap(tapped), Effect::SkipNextUntap(frozen)] = effects else {
            return None;
        };
        if tapped != frozen || !matches!(tapped, Objects::TriggeredOn) {
            return None;
        }
        let tap = self.effect(tap).join(" ");
        Some(format!(
            "{tap} and it doesn't untap during its controller's next untap step"
        ))
    }
}

/// [`joined_by_then`], or "Create a 2/1 green Spider creature token with reach, then you gain 1
/// life for each Spider you control", or "Investigate, then target creature gets +1/+1 until end
/// of turn for each Clue you control", whose count includes the token just created.
pub(super) fn continues_with_then(before: &Effect, after: &Effect) -> bool {
    let counts_the_token = matches!(
        (before, after),
        (
            Effect::CreateTokens {
                player: Players::You,
                count: Amount::Fixed(1),
                ..
            },
            Effect::GainLife {
                player: Players::You,
                amount: Amount::Count(_),
            }
        ) | (
            Effect::Keyword(KeywordEffect::Investigate {
                player: Players::You,
                ..
            }),
            Effect::Modify {
                modifications: [Modification::ModifyPtBy {
                    power: Amount::Count(_),
                    ..
                }],
                ..
            }
        )
    );
    counts_the_token || joined_by_then(before, after)
}

/// Whether an expression that `walk` visits reads what an instruction sacrificed
/// ([`Objects::Sacrificed`]).
fn reads_sacrificed(walk: impl FnOnce(&mut dyn FnMut(crate::Node<'_>))) -> bool {
    let mut found = false;
    walk(&mut |node| {
        found |= matches!(node, crate::Node::Objects(Objects::Sacrificed));
    });
    found
}

/// "Draw X cards, then you may put a permanent card with mana value X or less from your hand
/// onto the battlefield, where X is ...": one sentence, so that its end explains both.
fn draws_and_puts_x(before: &Effect, after: &Effect) -> bool {
    let (Effect::Draw { count, .. }, Effect::Choose { hidden: true, .. }) = (before, after) else {
        return false;
    };
    reads_sacrificed(|visit| count.walk(visit)) && reads_sacrificed(|visit| after.walk(visit))
}

/// Whether Oracle text joins two instructions with ", then": "draw a card, then discard a
/// card", "shuffles ... into their library, then draws seven cards".
#[allow(clippy::too_many_lines, reason = "one arm per pair of instructions")]
pub(super) fn joined_by_then(before: &Effect, after: &Effect) -> bool {
    if let (Effect::Exile(_), Effect::PutOntoBattlefield(onto)) = (before, after) {
        return onto.objects == Objects::Those;
    }
    if draws_for_each_discard(before, after) {
        return false;
    }
    if draws_and_puts_x(before, after) {
        return true;
    }
    matches!(
        (before, after),
        (
            // "Draw four cards, then discard three cards at random."
            Effect::Draw { .. },
            Effect::Discard { .. } | Effect::PutBack { .. } | Effect::DiscardAtRandom { .. }
        ) | (
            // "Return up to one target instant card and up to one target sorcery card from your
            // graveyard to your hand, then discard a card."
            Effect::ReturnToHand(Objects::And(..)),
            Effect::Discard { .. }
        ) | (
            // "Draw a card for each artifact you control, then put this artifact into its owner's
            // library third from the top."
            Effect::Draw { .. },
            Effect::PutIntoLibrary {
                objects: Objects::This,
                ..
            }
        ) | (
            // "Return this card to its owner's hand, then discard a card at random."
            Effect::ReturnToHand(_),
            Effect::DiscardAtRandom { .. }
        ) | (
            // "Exile target creature, then proliferate", "counter target spell, then proliferate".
            Effect::Exile(_) | Effect::AddCounters { .. } | Effect::Counter(_),
            Effect::Proliferate
        ) | (
            // "Target player scries X, then draws a card".
            Effect::Discard { .. }
                | Effect::DiscardAtRandom { .. }
                | Effect::ShuffleInto { .. }
                | Effect::PutAnyOnBottom { .. }
                | Effect::Scry { .. },
            Effect::Draw { .. }
        ) | (
            // "You get X {E}, then you may pay any amount of {E}".
            Effect::AddPlayerCounters { .. },
            Effect::MayPayAnyCounters { .. }
        ) | (
            Effect::Exile(Objects::InZoneOf { .. }),
            Effect::ShuffleInto { .. }
        ) | (
            // "Choose a card name, then target player mills a card". "Target opponent reveals
            // their hand" is a sentence of its own, as Fertile Imagination says after "Choose a
            // card type."
            Effect::ChooseValue { .. },
            Effect::Mill { .. }
                | Effect::Reveal(
                    Objects::This
                        | Objects::Target(_)
                        | Objects::AttachedTo
                        | Objects::Those
                        | Objects::Each
                        | Objects::LastOfThose
                        | Objects::Sacrificed
                        | Objects::DestroyedBySpell
                        | Objects::CounteredSources
                        | Objects::Tapped
                        | Objects::Milled
                        | Objects::TriggeredOn
                        | Objects::TriggeredOnIn(_)
                        | Objects::ThisIn(_)
                        | Objects::Granter
                        | Objects::ExiledWithThis
                        | Objects::Pair
                        | Objects::And(..)
                        | Objects::LibraryTop { .. }
                        | Objects::Matching(..)
                        | Objects::ExceptThose(_)
                        | Objects::ExceptThoseOf(..)
                        | Objects::PutOntoBattlefieldWithThis
                        | Objects::Convoked
                        | Objects::Carried
                        | Objects::CarriedYouControl
                        | Objects::CardsIn { .. }
                        | Objects::Everywhere(_)
                        | Objects::Paid(_)
                        | Objects::Other(_)
                        | Objects::All { .. }
                        | Objects::RevealedBy(_)
                        | Objects::DrawnThisTurn(_)
                )
        ) | (
            // "Create a creature token, then mill a card."
            Effect::CreateTokens {
                player: Players::You,
                ..
            },
            Effect::Mill {
                player: Players::You,
                ..
            }
        ) | (
            // "Mill a card, then draw a card."
            Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::Draw {
                player: Players::You,
                ..
            }
        ) | (
            // "This creature gets +X/+0 until end of turn, then you may have it fight that
            // creature."
            Effect::Modify { .. },
            Effect::May {
                effect: Effect::Fight(..),
                ..
            }
        ) | (
            // "Target player draws a card, then up to one target creature you control
            // connives."
            Effect::Draw { .. },
            Effect::Keyword(KeywordEffect::Connive {
                objects: Objects::Target(_),
                ..
            })
        ) | (
            // "Mill two cards, then you may return a permanent card from your graveyard to your
            // hand." The optional step must be the milling player's own and must not name a
            // target, since Oracle's choice happens on resolution.
            Effect::Mill {
                player: Players::You,
                ..
            },
            Effect::May {
                player: Players::You,
                effect: Effect::ReturnToHand(
                    Objects::Matching(..) | Objects::CardsIn { .. } | Objects::Those
                ),
            }
        ) | (
            // "Exile Jace, then return him to the battlefield transformed".
            Effect::Exile(Objects::This),
            Effect::ReturnTransformed {
                cards: Objects::This | Objects::Those,
                ..
            } | Effect::ReturnToBattlefield(Objects::Those)
                // "Exile ~, then return target card to your hand."
                | Effect::ReturnToHand(_)
                | Effect::ShuffleInto { .. }
        )
    )
}

/// "Discard a card. Then draw a card for each card you've discarded this turn."
fn draws_for_each_discard(before: &Effect, after: &Effect) -> bool {
    matches!(
        (before, after),
        (
            Effect::Discard { .. },
            Effect::Draw {
                count: Amount::Tally(_, Tally::CardsDiscarded, _),
                ..
            }
        )
    )
}

/// Whether Oracle starts a new sentence with "Then", as with a draw for half the X counters
/// the preceding instruction put on a permanent, or for each card discarded this turn.
pub(super) fn starts_sentence_with_then(before: &Effect, after: &Effect) -> bool {
    draws_for_each_discard(before, after)
        // "Draw a card. Then you may exile an artifact or creature card from your hand."
        || matches!(
            (before, after),
            (Effect::Draw { .. }, Effect::Choose { optional: true, prompt, .. })
                if prompt.places[0] == crate::Place::Exile
        )
        || super::shared_subject::counts_the_counter_just_put(before, after)
        || matches!(
            (before, after),
            (_, Effect::Amass { .. } | Effect::Shuffle { .. })
                // "Put a blight counter on it. Then for each blight counter on it, ..."
                | (Effect::AddCounters { .. }, Effect::LoseLifeUnlessEach { .. })
                // "Double the number of each kind of counter on it. Then for each nontoken permanent
                // attached to it, create a token that's a copy of that permanent ..."
                | (
                    Effect::DoubleCounters { .. },
                    Effect::CreateCopies {
                        arrival: crate::Arrival {
                            attached_to: Some(_),
                            ..
                        },
                        ..
                    }
                )
                // "Exile up to one target ... card ... with a memory counter on it. Then for each
                // creature card you own in exile with a memory counter on it, create ..."
                | (
                    Effect::AddCounters { .. },
                    Effect::CreateCopies {
                        of: Objects::All {
                            zone: crate::Zone::Exile,
                            ..
                        },
                        ..
                    }
                )
                // "Copy that spell, except the copy isn't legendary. Then put a +1/+1 counter on
                // this creature."
                | (Effect::CopySpell { .. }, Effect::AddCounters { .. })
                // "Double the power and toughness of target creature you control until end of
                // turn. Then it fights ..."
                | (
                    Effect::Modify {
                        modifications: [Modification::MultiplyPt { .. }],
                        ..
                    },
                    Effect::Fight(..)
                )
                // "Create a token that's a copy of it. Then exile all other Nightmare tokens
                // you control."
                | (Effect::CreateCopies { .. }, Effect::Exile(Objects::ExceptThose(_)))
                // "Put X +1/+1 counters on Sita Varma. Then you may have the base power and
                // toughness of each other creature you control become ..."
                | (
                    Effect::AddCounters { .. },
                    Effect::May {
                        effect: Effect::Modify {
                            modifications: [Modification::SetBasePt(..)],
                            ..
                        },
                        ..
                    }
                )
                | (
                    Effect::AddCounters {
                        count: Amount::X,
                        ..
                    },
                    Effect::Draw {
                        count: Amount::Half { of: Amount::X, .. },
                        ..
                    }
                )
        )
}

/// Whether `effect` is a sentence of its own after the damage it reads: "Razor Rings deals 4 damage
/// to target creature. You gain life equal to the excess damage dealt this way."
const fn gains_excess_damage(effect: &Effect) -> bool {
    matches!(
        effect,
        Effect::GainLife {
            amount: Amount::ExcessDamage(_),
            ..
        }
    )
}

/// Whether Oracle text joins two instructions with "and": a player losing life and you
/// gaining it, one player gaining life and getting counters, creating tokens and exiling cards,
/// or putting counters on something and drawing a card (Yawgmoth, Thran Physician).
#[allow(clippy::too_many_lines)] // One match, a pattern per pair of instructions.
pub(super) fn joined_by_and(before: &Effect, after: &Effect, following: Option<&Effect>) -> bool {
    if let (
        Effect::GainLife { player: first, .. },
        Effect::AddPlayerCounters { player: second, .. },
    ) = (before, after)
    {
        return first == second;
    }
    if gains_excess_damage(after) {
        return false;
    }
    // "Put a +1/+1 counter on target attacking creature and untap it."
    if let (
        Effect::AddCounters {
            objects: Objects::Target(counted),
            ..
        },
        Effect::Untap(Objects::Target(untapped)),
    ) = (before, after)
    {
        return counted == untapped;
    }
    // A single counter on the source and a single draw share a sentence, unless the draw
    // already forms a sentence with the discard that follows it.
    if let (
        Effect::AddCounters {
            objects: Objects::This,
            count: Amount::Fixed(1),
            ..
        },
        Effect::Draw {
            player: Players::You,
            count: Amount::Fixed(1),
        },
    ) = (before, after)
    {
        return !matches!(
            following,
            Some(Effect::Discard {
                player: Players::You,
                ..
            })
        );
    }
    if loses_life_and(before, after) {
        return true;
    }
    matches!(
        (before, after),
        (
            // "Sacrifice it and each opponent loses 1,000 life."
            Effect::Sacrifice(Objects::This),
            // "Sacrifice it and create a Treasure token."
            Effect::LoseLife {
                player: Players::EachOpponent,
                ..
            } | Effect::CreateTokens {
                player: Players::You,
                ..
            }
        ) | (
            // "Draw a card and put a +1/+1 counter on this creature."
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(1),
            },
            Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(1),
                ..
            }
        ) | (
            // "Put a +1/+1 counter on Syr Vondam and you gain 1 life."
            Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(1),
                ..
            },
            Effect::GainLife {
                player: Players::You,
                ..
            }
        ) | (
            Effect::CreateTokens {
                player: Players::You,
                ..
            },
            Effect::Exile(_)
        ) | (
            // "It deals 1 damage to target opponent and you gain 1 life."
            Effect::DealDamage { .. },
            Effect::GainLife {
                player: Players::You,
                ..
            }
        ) | (
            // "Create a tapped 4/4 Beast creature token and untap this creature."
            Effect::CreateTokens {
                player: Players::You,
                arrival: Arrival::TAPPED,
                ..
            },
            Effect::Untap(Objects::This)
        ) | (
            Effect::ReturnToHand(Objects::This),
            Effect::Venture {
                player: Players::You
            }
        ) | (
            // "Put a -1/-1 counter on up to one target creature and draw a card".
            Effect::AddCounters {
                objects: Objects::Target(_),
                ..
            },
            Effect::Draw {
                player: Players::You,
                ..
            }
        ) | (
            // "You gain 3 life and draw a card", "you gain 1 life and scry 1", "you gain 3
            // life and create two 2/1 green Spider creature tokens with reach".
            Effect::GainLife {
                player: Players::You,
                ..
            },
            Effect::Draw {
                player: Players::You,
                ..
            } | Effect::Scry {
                player: Players::You,
                ..
            } | Effect::CreateTokens {
                player: Players::You,
                ..
            }
        )
    )
}

/// "Target player loses 1 life and you gain 1 life", "you lose 1 life and create a Clue token".
const fn loses_life_and(before: &Effect, after: &Effect) -> bool {
    matches!(
        (before, after),
        (
            Effect::LoseLife { .. },
            Effect::GainLife {
                player: Players::You,
                ..
            }
        ) | (
            Effect::LoseLife {
                player: Players::You,
                ..
            },
            Effect::CreateTokens {
                player: Players::You,
                ..
            }
        )
    )
}

/// Adds `clause` to `clauses`, joined to the last with ", then" where `then` says so:
/// "Choose a card name, then target player mills a card".
pub(super) fn push_joined(clauses: &mut Vec<String>, clause: String, then: bool) {
    match clauses.last_mut() {
        Some(last) if then => {
            last.push_str(", then ");
            last.push_str(&clause);
        }
        _ => clauses.push(clause),
    }
}
