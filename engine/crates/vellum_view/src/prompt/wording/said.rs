//! The words of the purposes whose strings are messages ([`Said`]), and the counts the session
//! adds to a button's message ([`counted`]).
//!
//! A purpose moved here has an entry of `data/words/en-US/prompts-picks.ftl` for each string;
//! the arranging, paying and declaring purposes are in `purposes.rs`.
//! Where the English text depends on a count, the message selects on it with a plural
//! selector, so no `{s}` and no `if n == 1` is left in Rust. The recording or composition each
//! string comes from is the comment above its message.

use vellum_engine::Zone;
use vellum_engine::card::{Part, Place, Prompt, Purpose};
use vellum_messages::{Arg, ArgName, Msg};

use super::looks::{of_them, of_what, processed, turned_face_down};
use super::{Does, Holes};

/// A prompt's strings as messages, each empty where the prompt has no such thing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Said {
    pub title: Msg,
    pub subtitle: Msg,
    /// The button that answers with what is picked.
    pub confirm: Msg,
    /// That button where the prompt takes several and counts them.
    pub counted: Msg,
    /// The button that answers with nothing.
    pub decline: Msg,
    /// The button that answers yes, and the one that answers no.
    pub yes: Msg,
    pub no: Msg,
    /// The button that answers as the session suggests.
    pub auto: Msg,
}

/// `message` with the number picked and the number the prompt takes, which only the holder of
/// the prompt's state knows. A message with an id gets them as its `picked` and `of`
/// variables, replacing any already there, so that the same message counted the same twice
/// is equal; text that is already final has its `{picked}` and `{of}` holes filled.
pub fn counted(message: &Msg, picked: usize, of: u16) -> Msg {
    match message {
        Msg::Literal(text) => Msg::literal(
            text.replace("{picked}", &picked.to_string())
                .replace("{of}", &of.to_string()),
        ),
        Msg::Id(id, args) => {
            let numbers = [
                ("picked", i64::try_from(picked).unwrap_or(i64::MAX)),
                ("of", i64::from(of)),
            ];
            let mut args: Vec<(ArgName, Arg)> = args
                .iter()
                .filter(|(name, _)| numbers.iter().all(|(key, _)| name.as_str() != *key))
                .cloned()
                .collect();
            args.extend(numbers.into_iter().filter_map(|(name, number)| {
                // A count no message of the files uses has no name to give.
                Some((ArgName::parse(name)?, Arg::Number(number)))
            }));
            Msg::Id(*id, args)
        }
    }
}

impl Said {
    /// A prompt that picks, with its title. Where picking nothing is an answer, submitting none
    /// gives it.
    pub(super) fn picks(title: Msg) -> Said {
        Said {
            title,
            confirm: Msg::prompt_submit(),
            counted: Msg::prompt_submit(),
            decline: counted(&Msg::prompt_submit(), 0, 0),
            ..Said::default()
        }
    }

    /// A chooser of one option: "Choose One" over what to do, with no button beside the options.
    fn choose_one(subtitle: Msg) -> Said {
        Said {
            title: Msg::prompt_modes_title(1),
            subtitle,
            ..Said::default()
        }
    }

    /// A browser that arranges, with its title.
    pub(super) fn arranges(title: Msg) -> Said {
        Said {
            title,
            confirm: Msg::prompt_done(),
            ..Said::default()
        }
    }

    /// A "may", with its question.
    pub(super) fn may(title: Msg) -> Said {
        Said {
            title,
            yes: Msg::prompt_take_action(),
            no: Msg::prompt_decline(),
            ..Said::default()
        }
    }

    /// `self` with its decline button the one that declines.
    pub(super) fn declining(self) -> Said {
        Said {
            decline: Msg::prompt_decline(),
            ..self
        }
    }
}

/// The card a question is about. A card asked about in a library is the top one, which the player
/// may not have seen, so it is named by its position and not as "that card". `others` says that
/// the card is another player's ([`Holes::others`]).
fn card_in(zone: Option<Zone>, others: bool) -> Msg {
    match zone {
        Some(Zone::Library) if others => Msg::prompt_card_owners_library(),
        Some(Zone::Library) => Msg::prompt_card_library(),
        _ => Msg::prompt_card(),
    }
}

/// Where the card asked about lies, as the words that end "Exile that card from your
/// graveyard?": none for the battlefield, which the question assumes, and
/// for a library, which [`card_in`] names. `others` says that the
/// card is another player's ([`Holes::others`]).
pub fn from_zone(zone: Option<Zone>, others: bool) -> Msg {
    match zone {
        Some(Zone::Graveyard) if others => Msg::prompt_from_owners_graveyard(),
        Some(Zone::Graveyard) => Msg::prompt_from_graveyard(),
        Some(Zone::Hand) if others => Msg::prompt_from_owners_hand(),
        Some(Zone::Hand) => Msg::prompt_from_hand(),
        Some(Zone::Exile) if others => Msg::prompt_from_shared_exile(),
        Some(Zone::Exile) => Msg::prompt_from_exile(),
        Some(Zone::Stack) if others => Msg::prompt_from_shared_stack(),
        Some(Zone::Stack) => Msg::prompt_from_stack(),
        Some(
            Zone::Battlefield
            | Zone::Library
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command,
        )
        | None => Msg::default(),
    }
}

/// The line under the title of a mode chooser: "Choose options." where one mode is chosen, and
/// how many are left where several are, which may repeat.
pub fn mode_subtitle(multiple: bool, repeat: bool, most: u16) -> Msg {
    let most = i64::from(most);
    if !multiple {
        Msg::prompt_modes_single()
    } else if repeat {
        Msg::prompt_modes_repeat(most)
    } else {
        Msg::prompt_modes_remaining(most)
    }
}

/// `named` of what the decision's filter describes, or `unnamed` where it names nothing.
fn named(what: Option<&str>, named: impl FnOnce(&str) -> Msg, unnamed: Msg) -> Msg {
    what.map_or(unnamed, named)
}

impl Holes<'_> {
    /// The words of `prompt`, whose cards lie in `zone`, with what `self` fills in.
    pub fn said(&self, prompt: &Prompt, zone: Option<Zone>) -> Said {
        self.moved(prompt, zone)
            .unwrap_or_else(|| self.said_purposes(prompt))
    }

    /// The words of a purpose of the picks and looks, or None for another.
    #[allow(clippy::too_many_lines)]
    fn moved(&self, prompt: &Prompt, zone: Option<Zone>) -> Option<Said> {
        let Prompt {
            purpose,
            part,
            most,
            count,
            places: [to, rest],
            ..
        } = *prompt;
        // Where a count of no cards or one is worded as one.
        let one = i64::from(most.max(1));
        let most = i64::from(most);
        let what = self.what;
        Some(match purpose {
            // The turn button passes, and says where passing leads: the prompt has no title.
            Purpose::Priority => Said {
                decline: Msg::prompt_pass(),
                ..Said::default()
            },
            Purpose::Target => Said::picks(named(
                what,
                |what| {
                    if self.optional && most == 1 {
                        Msg::prompt_target_up_to_one(what)
                    } else {
                        Msg::prompt_target_title(what)
                    }
                },
                Msg::prompt_target_unnamed(),
            )),
            Purpose::Retarget => Said::picks(Msg::prompt_retarget_title()).declining(),
            // A count says several targets could change, and which one does is the question.
            Purpose::ChangeTarget if count > 1 => Said::picks(Msg::prompt_retarget_which()),
            Purpose::ChangeTarget => Said::picks(Msg::prompt_retarget_title()),
            // Arena asks it even of a player with one creature (vh8OpGnYC1U 35:12.0).
            Purpose::RingBearer => Said::picks(Msg::prompt_ring_bearer_title()),
            Purpose::Modes => Said {
                title: Msg::prompt_modes_title(i64::from(count)),
                subtitle: mode_subtitle(count > 1, false, self.most),
                confirm: if count > 1 {
                    Msg::prompt_done()
                } else {
                    Msg::default()
                },
                ..Said::default()
            },
            Purpose::Dungeon => Said {
                title: Msg::prompt_dungeon_title(),
                ..Said::default()
            },
            Purpose::Room => Said {
                title: Msg::prompt_room_title(),
                ..Said::default()
            },
            // Choose One (krskVfn2v5Q 16:53.0) with a composed instruction.
            Purpose::RemoveCounterKind if prompt.moves_counter() => {
                Said::choose_one(Msg::prompt_move_counter_kind_subtitle())
            }
            Purpose::RemoveCounterKind => {
                Said::choose_one(Msg::prompt_remove_counter_kind_subtitle())
            }
            // Composed: the kind of counter an effect puts, chosen as it resolves.
            Purpose::AddCounterKind => Said {
                title: Msg::prompt_modes_title(1),
                subtitle: Msg::prompt_add_counter_kind_subtitle(),
                ..Said::default()
            },
            // The words of a modal ability's chooser, with composed options.
            Purpose::Form => Said::choose_one(Msg::prompt_modes_single()),
            // Composed: the keyword an effect gives, the token it creates or card it copies, the
            // door it unlocks or locks, which of two instructions to follow, or a vote.
            Purpose::ChooseKeyword
            | Purpose::CreateTokenKind
            | Purpose::CardToCopy
            | Purpose::Door
            | Purpose::OneOf
            | Purpose::Vote => Said {
                title: Msg::prompt_modes_title(1),
                ..Said::default()
            },
            // Arena: `nvFECVD1Sfg` 56:10.0 and `4_5h98ZoL50` 1:09:30.0.
            Purpose::Anchor => Said::choose_one(Msg::prompt_act_subtitle()),
            // Choose One over "Select a zone to search." (`TxBsHuzGkzQ` 32:51.5).
            Purpose::SearchZone => Said::choose_one(Msg::prompt_search_zone_subtitle()),
            Purpose::Learn => Said {
                title: Msg::prompt_learn_title(),
                ..Said::default()
            },
            // Arena: `0VsYGs88NXA` 40:00.5 and `4NAmeM3Eoj4` 32:52.0.
            Purpose::CostChoice => Said {
                title: Msg::prompt_cost_choice_title(),
                subtitle: Msg::prompt_cost_choice_subtitle(),
                ..Said::default()
            },
            // Composed: the keyword and its number, as Arena titles a fabricate choice.
            Purpose::RemoveCountersAmong => Said::picks(named(
                what,
                |what| Msg::prompt_remove_counters_among_title(what),
                Msg::prompt_remove_counters_among_unnamed(),
            )),
            // Arena: `g_Oit-lEcs4` 12:08.0 and 20:49.0.
            Purpose::Behold => Said::picks(named(
                what,
                |what| Msg::prompt_behold_title(what),
                Msg::prompt_behold_unnamed(),
            )),
            Purpose::Blight => Said::picks(Msg::prompt_blight_title(i64::from(self.count))),
            // Arena: `yL8aHeztXdY` 55:40 and `fsCskc9PJC4` 25:55. The button that ends the
            // question declines.
            Purpose::Forage => Said {
                title: Msg::prompt_forage_title(),
                confirm: Msg::prompt_decline(),
                ..Said::default()
            },
            // Arena: `KjeB9GiU-3c` 1:02:17.7 (Highway Robbery).
            Purpose::MayPayEither => Said {
                title: Msg::prompt_may_pay_either_title(),
                subtitle: Msg::prompt_may_pay_either_subtitle(),
                ..Said::default()
            },
            // Arena: `yL8aHeztXdY` 27:09 and `fsCskc9PJC4` 33:15.
            Purpose::ForageCost => Said::picks(Msg::prompt_forage_cost_title()),
            // Composed: the recordings show no card that takes turns with a pile.
            Purpose::DigAlternate => Said::picks(if to == Place::Bottom {
                Msg::prompt_dig_alternate_bottom(Msg::hud_notices_opponent())
            } else {
                Msg::prompt_dig_alternate_hand()
            }),
            // A card of the chooser's own hand to exile, as Gemstone Caverns' and Karn
            // Liberated's, is worded as a hand cost is: "(Gemstone Caverns) Exile a card."
            // (`Jid9FrYiQSs 23:28.0`, `Jid9FrYiQSs 29:17.5`), less the asker's name.
            Purpose::Choose
                if matches!(zone, Some(Zone::Hand)) && matches!(to, Place::Exile) && most <= 1 =>
            {
                Said::picks(named(
                    what,
                    |what| Msg::prompt_exile_cost_title(what),
                    Msg::prompt_exile_cost_unnamed(),
                ))
            }
            // Composed: a pick among the cards an effect put into graveyards, of the one that
            // returns, titled with what the instruction says.
            Purpose::Choose
                if matches!(zone, Some(Zone::Graveyard))
                    && matches!(to, Place::Battlefield)
                    && most <= 1 =>
            {
                Said::picks(named(
                    what,
                    |what| Msg::prompt_choose_return(what),
                    Msg::prompt_choose_return_unnamed(),
                ))
            }
            Purpose::Choose if self.does == Does::CopyChosen && what.is_some() => {
                Said::picks(named(
                    what,
                    |what| Msg::prompt_enter_as_copy_card(what),
                    Msg::prompt_enter_as_copy_title(),
                ))
            }
            Purpose::Throw => Said {
                title: Msg::prompt_flick_to_throw(),
                ..Said::default()
            },
            Purpose::Choose => Said {
                subtitle: match (zone, what) {
                    // The search has already found these cards. Name the destination
                    // of the chosen one, so the two lands in the browser are unambiguous.
                    (Some(Zone::Library), _) if to != Place::None && rest != Place::None => {
                        of_them(to, false, one)
                    }
                    (Some(Zone::Exile), Some(what)) if most <= 1 => {
                        Msg::prompt_choose_from_exile(what)
                    }
                    (_, Some(what)) if most > i64::from(u8::MAX) => {
                        Msg::prompt_choose_any_number_of(what)
                    }
                    _ => Msg::default(),
                },
                // "Any number of" has no most to say: each pick of the run asks for more
                // than a card can print.
                ..Said::picks(if most > i64::from(u8::MAX) {
                    Msg::prompt_choose_any_number()
                } else {
                    Msg::prompt_choose_title(one)
                })
            },
            Purpose::EnterAsCopy if matches!(zone, Some(Zone::Graveyard)) => Said::picks(named(
                what,
                |what| Msg::prompt_enter_as_copy_card(what),
                Msg::prompt_enter_as_copy_title(),
            ))
            .declining(),
            Purpose::EnterAsCopy => Said::picks(Msg::prompt_enter_as_copy_title()).declining(),
            // The stack shows only the ability that returns the Aura, so the title names it.
            Purpose::Enchant => Said::picks(
                self.source
                    .map_or_else(Msg::prompt_enchant_unnamed, Msg::prompt_enchant_title),
            ),
            Purpose::Attach => Said::picks(
                self.source
                    .map_or_else(Msg::prompt_attach_unnamed, Msg::prompt_attach_title),
            ),
            Purpose::Discard if matches!(to, Place::Top) => {
                Said::picks(Msg::prompt_put_on_top_title())
            }
            Purpose::Discard if count != 0 => {
                Said::picks(Msg::prompt_discard_up_to_title(most)).declining()
            }
            // Fold the yes-or-no question into a hand pick with Decline and Submit 0.
            // A discard with no filter reads "Discard a card?" (3sEoP_s4DQE 35:54.2,
            // IEXcjBn3BXk 45:46.0). A cost to enter names its filter.
            Purpose::Discard if part == Part::Whether => {
                Said::picks(what.filter(|_| most <= 1).map_or_else(
                    || Msg::prompt_discard_whether_unnamed(most),
                    Msg::prompt_discard_whether,
                ))
                .declining()
            }
            // Connive's discard says what a nonland card gets (`_IBqPx0gcag 7:59.5`).
            Purpose::Discard if self.does == Does::Connive => {
                Said::picks(Msg::prompt_discard_connive())
            }
            // Recruit's discard says what a nonland card creates, as connive's does.
            Purpose::Discard if self.does == Does::Recruit => {
                Said::picks(Msg::prompt_discard_recruit())
            }
            // A cost that names its cards, retrace's "Discard a land card." (`IEXcjBn3BXk 32:07.5`).
            Purpose::Discard if part == Part::Pick && most <= 1 && what.is_some() => {
                Said::picks(named(
                    what,
                    |what| Msg::prompt_discard_named(what),
                    Msg::prompt_discard_title(one),
                ))
            }
            // "Discard two cards unless you discard an artifact card": one of those the
            // filter names alone, or the cards the effect discards.
            Purpose::Discard if part == Part::Instead => Said::picks(named(
                what,
                |what| Msg::prompt_discard_instead(what, most),
                Msg::prompt_discard_title(one),
            )),
            Purpose::Discard => Said::picks(Msg::prompt_discard_title(one)),
            Purpose::Cleanup => Said::picks(Msg::prompt_cleanup_title(one)),
            Purpose::PutOnBottom => Said {
                counted: Msg::prompt_done(),
                decline: Msg::prompt_done(),
                ..Said::arranges(Msg::prompt_put_on_bottom_title(one))
            },
            Purpose::LegendRule => Said::picks(Msg::prompt_legend_rule_title()),
            Purpose::EmpowerJace => Said::picks(Msg::prompt_empower_jace()),
            Purpose::EnterOrder => Said::picks(Msg::prompt_enter_order_title()),
            Purpose::PileOrder => Said::picks(Msg::prompt_pile_order_title()),
            Purpose::CopyOrder => Said::picks(Msg::prompt_copy_order_title()),
            Purpose::Replace => Said::picks(Msg::prompt_replace_title()).declining(),
            // A look at a graveyard that may return one card the filter describes to its
            // hand.
            Purpose::Look
                if matches!(zone, Some(Zone::Graveyard))
                    && matches!(to, Place::Hand)
                    && most <= 1 =>
            {
                Said {
                    subtitle: named(
                        what,
                        |what| Msg::prompt_look_graveyard_subtitle(what),
                        Msg::prompt_look_graveyard_unnamed(),
                    ),
                    ..Said::picks(Msg::prompt_look_graveyard_title()).declining()
                }
            }
            // A multi-card look counts the selected cards even when none are selected
            // (nBj2ikeYCtk 0:06.5, 4:02.5 and 20:18.0).
            // "Any number of" them has no most to say.
            Purpose::Look
                if self.optional && to == Place::Battlefield && most == i64::from(u8::MAX) =>
            {
                Said::picks(named(
                    what,
                    |what| Msg::prompt_look_battlefield_any(what),
                    Msg::prompt_look_battlefield_any_unnamed(),
                ))
            }
            Purpose::Look if self.optional && to == Place::Battlefield && most > 1 => Said {
                subtitle: named(
                    what,
                    |what| Msg::prompt_look_battlefield_up_to(what, most),
                    Msg::prompt_look_battlefield_up_to_unnamed(most),
                ),
                ..Said::picks(Msg::prompt_look_battlefield_heading(most))
            },
            Purpose::Look
                if let Does::TurnFaceDown(way) = self.does
                    && to == Place::Battlefield =>
            {
                Said::picks(turned_face_down(way, most))
            }
            Purpose::Look if self.does == Does::ExileFaceDown && to == Place::Exile => {
                Said::picks(Msg::prompt_look_exile_face_down(most))
            }
            // Taking none is asked first (`Part::Whether`) and folded into the look. A look
            // that takes one card the filter describes names it.
            Purpose::Look => {
                let asks = matches!(part, Part::Whether);
                let named = (most <= 1)
                    .then(|| what.and_then(|what| of_what(to, asks, what)))
                    .flatten();
                Said::picks(named.unwrap_or_else(|| of_them(to, asks, most))).declining()
            }
            Purpose::TakeByType | Purpose::TakeByCastType => Said {
                subtitle: Msg::prompt_take_by_type_subtitle(),
                ..Said::picks(Msg::prompt_take_by_type_title(most)).declining()
            },
            // A search that exiles what it finds is one browser headed "Exile", answered by
            // "Done" whatever is picked (`tovCPHl-gOM 40:24.0`).
            Purpose::Search if matches!(to, Place::Exile) => Said {
                confirm: Msg::prompt_done(),
                counted: Msg::prompt_done(),
                decline: Msg::prompt_done(),
                ..Said::picks(Msg::prompt_search_exile_title())
            },
            Purpose::Search if most == 1 && self.optional && zone == Some(Zone::Library) => Said {
                subtitle: named(
                    what,
                    |what| Msg::prompt_search_title(what),
                    Msg::prompt_search_unnamed(),
                ),
                ..Said::picks(Msg::prompt_search_up_to_one()).declining()
            },
            Purpose::KeepByPower => Said::picks(Msg::prompt_keep_power(i64::from(count))),
            Purpose::KeepUpTo => Said::picks(Msg::prompt_keep_up_to(i64::from(count))),
            Purpose::KeepExactly => Said::picks(Msg::prompt_keep_exactly(i64::from(count))),
            // A search for several says how many, and "up to" where it may find fewer.
            Purpose::Search | Purpose::SearchDifferentNames | Purpose::SearchDifferentPowers
                if most > 1 =>
            {
                Said::picks(if self.optional {
                    named(
                        what,
                        |what| Msg::prompt_search_up_to_several(what, most),
                        Msg::prompt_search_up_to_several_unnamed(most),
                    )
                } else {
                    named(
                        what,
                        |what| Msg::prompt_search_several(what, most),
                        Msg::prompt_search_several_unnamed(most),
                    )
                })
                .declining()
            }
            Purpose::Search
            | Purpose::SearchPair
            | Purpose::SearchDifferentNames
            | Purpose::SearchDifferentPowers => Said::picks(named(
                what,
                |what| Msg::prompt_search_title(what),
                Msg::prompt_search_unnamed(),
            ))
            .declining(),
            Purpose::Untap => Said::picks(Msg::prompt_untap_title(most)),
            // Composed: the untap step's choice of what stays tapped, as Arena's pick of lands
            // to untap is said, answered by "Submit" and the number picked.
            Purpose::KeepTapped => Said::picks(Msg::prompt_keep_tapped_title()),
            Purpose::ManifestDread => Said::picks(Msg::prompt_manifest_dread_title()),
            Purpose::ReturnToHandCost => Said::picks(named(
                what,
                |what| Msg::prompt_return_to_hand_cost_title(one, what),
                Msg::prompt_return_to_hand_cost_unnamed(one),
            )),
            Purpose::KeepByType => Said::picks(super::keep_by_type(count)),
            Purpose::Proliferate => Said {
                subtitle: Msg::prompt_proliferate_subtitle(),
                ..Said::picks(Msg::prompt_proliferate_title())
            },
            // Composed: the pick of hand cards to splice ends with Done, whether it took any or
            // none, as an arranging browser does.
            Purpose::Splice => Said {
                subtitle: Msg::prompt_splice_subtitle(),
                counted: Msg::prompt_done(),
                decline: Msg::prompt_done(),
                ..Said::arranges(Msg::prompt_splice_title())
            },
            // Composed: amplify's pick of hand cards to reveal ends with Done, as splice's does.
            Purpose::Amplify => Said {
                subtitle: Msg::prompt_amplify_subtitle(),
                counted: Msg::prompt_done(),
                decline: Msg::prompt_done(),
                ..Said::arranges(Msg::prompt_amplify_title(i64::from(count)))
            },
            // Composed: a mana ability's pick of hand cards to reveal ends with Done, as amplify's
            // does.
            Purpose::RevealForMana | Purpose::RevealAsEnters => Said {
                counted: Msg::prompt_done(),
                decline: Msg::prompt_done(),
                ..Said::arranges(Msg::prompt_reveal_for_mana_title())
            },
            // Soulbond's pick of up to one creature, which a decline ends unpaired.
            Purpose::Pair => Said::picks(Msg::prompt_pair_title()).declining(),
            // Cipher's pick of up to one creature, which a decline ends with the card not exiled.
            // `open.rs` names the card.
            Purpose::EncodeCreature => {
                Said::picks(Msg::prompt_encode_creature_unnamed()).declining()
            }
            // "Tap three untapped artifacts you control.", a cost that can't be declined.
            Purpose::TapX => Said::picks(Msg::prompt_tap_named_title(what.unwrap_or_default())),
            // "Untap two tapped creatures you control.", a cost that can't be declined.
            Purpose::UntapCost => {
                Said::picks(Msg::prompt_untap_named_title(what.unwrap_or_default()))
            }
            Purpose::TapCost => self.tap_cost(),
            // Composed: the permanents an effect offers to sacrifice, all of them or none.
            Purpose::MaySacrifice => {
                // With mana as well, the whole cost is named before the pick.
                let title = match self.cost {
                    Some(cost) => Msg::prompt_may_sacrifice_pay(cost),
                    None => Msg::prompt_may_sacrifice_title(i64::from(count)),
                };
                Said::picks(title).declining()
            }
            // An optional sacrifice, asked first (`Part::Whether`) and folded into the pick:
            // "Sacrifice a creature?" over Decline and Submit 0.
            // Emerge's cost names the permanent as a choice, "Select an artifact to sacrifice."
            // (`TbrYIs2juCw 54:31.5`).
            // Any number of permanents sacrificed for a lower cost, whose count names their
            // kind; emerge's one sacrifice has no count.
            Purpose::Sacrifice if self.does == Does::Emerge && count != 0 => Said::picks(
                Msg::prompt_sacrifice_any_number(super::holes::sacrificed_kind(count)),
            ),
            // Arena: "Choose up to 1 nonland permanent to sacrifice or card to discard. You
            // will lose 4 life if nothing is selected.", over "Lose 4 Life", which reads
            // "Submit 1" once something is picked (`yL8aHeztXdY` 16:34).
            Purpose::SacrificeOrDiscard if let Does::DiscardSeveral(cards) = self.does => Said {
                decline: Msg::prompt_sacrifice_or_discard_lose(i64::from(count)),
                ..Said::picks(Msg::prompt_sacrifice_or_discard_several_title(
                    i64::from(cards),
                    i64::from(count),
                ))
            },
            Purpose::SacrificeOrDiscard if count == 0 => {
                Said::picks(Msg::prompt_sacrifice_or_discard_no_life(most))
            }
            Purpose::SacrificeOrDiscard => Said {
                decline: Msg::prompt_sacrifice_or_discard_lose(i64::from(count) * most),
                ..Said::picks(Msg::prompt_sacrifice_or_discard_title(
                    most,
                    i64::from(count),
                ))
            },
            Purpose::Sacrifice if self.does == Does::Emerge => {
                Said::picks(Msg::prompt_sacrifice_emerge())
            }
            Purpose::Sacrifice if part == Part::Whether => Said::picks(named(
                what,
                |what| Msg::prompt_sacrifice_whether(what),
                Msg::prompt_sacrifice_whether_unnamed(),
            ))
            .declining(),
            // A pick that may end at once and names no filter, as exploit's at most one creature
            // and devour's any number of them: the card type is the prompt's count.
            Purpose::Sacrifice if self.optional && what.is_none() => {
                let kind = super::holes::sacrificed_kind(count);
                if most == 1 {
                    Said::picks(Msg::prompt_sacrifice_up_to_one(kind)).declining()
                } else {
                    Said::picks(Msg::prompt_sacrifice_any_number(kind))
                }
            }
            Purpose::Sacrifice if self.optional && self.does == Does::AnyNumber => {
                Said::picks(Msg::prompt_any_number_sacrifice(what.unwrap_or_default()))
            }
            Purpose::AttachEach => {
                Said::picks(Msg::prompt_any_number_attach(what.unwrap_or_default()))
            }
            Purpose::RemoveCounterEach => Said::picks(Msg::prompt_any_number_counter(
                super::purposes::counter_name(count),
                what.unwrap_or_default(),
            )),
            Purpose::Sacrifice => Said::picks(named(
                what,
                |what| Msg::prompt_sacrifice_title(what),
                Msg::prompt_sacrifice_unnamed(one),
            )),
            // Any number of cards exiled for a lower cost, ended by Submit 0.
            Purpose::ExileCost if self.does == Does::Emerge => {
                Said::picks(Msg::prompt_any_number_exile(what.unwrap_or_default()))
            }
            // Champion's, asked first and folded into the pick, as exploit's sacrifice is.
            Purpose::ExileCost if part == Part::Whether => {
                Said::picks(Msg::prompt_exile_cost_whether(what.unwrap_or_default())).declining()
            }
            // Frog says "Choose 3" over "Exile three cards."; one card is composed on that.
            Purpose::ExileCost if matches!(zone, Some(Zone::Graveyard)) => Said {
                subtitle: if most <= 1 {
                    named(
                        what,
                        |what| Msg::prompt_exile_cost_title(what),
                        Msg::prompt_exile_cost_unnamed(),
                    )
                } else {
                    Msg::prompt_exile_cost_many(most)
                },
                ..Said::picks(Msg::prompt_choose_title(one))
            },
            // A hand cost names the card's color with no heading.
            Purpose::ExileCost => Said::picks(if most <= 1 {
                named(
                    what,
                    |what| Msg::prompt_exile_cost_title(what),
                    Msg::prompt_exile_cost_unnamed(),
                )
            } else {
                Msg::prompt_exile_cost_many(most)
            }),
            Purpose::ExileOtherCost if matches!(zone, Some(Zone::Graveyard)) => {
                Said::chooses(one, Msg::prompt_exile_other_cost_title(one))
            }
            Purpose::ExileOtherCost => Said::picks(Msg::prompt_exile_other_cost_title(one)),
            // Arena heads its nearest pick, of a card exiled with Currency Converter to put into a
            // graveyard, "Choose One" over the sentence (3sEoP_s4DQE 20:30.5, 27:06.0).
            Purpose::Process => Said::chooses(one, processed(what, one)),
            // A prompt that opens at its second part, the first's picks made, is Arena's
            // "Order Cards" over the end of the library its cards go to.
            Purpose::Arrange if part == Part::Second => Said {
                subtitle: match rest {
                    Place::Bottom => Msg::prompt_arrange_bottom(),
                    Place::Top | Place::OnTop => Msg::prompt_arrange_top(),
                    _ => Msg::default(),
                },
                ..Said::arranges(Msg::prompt_arrange_title())
            },
            // Picking cards to keep from a look has a counted heading and the instruction
            // underneath it (SN9QFe2kM4Y 54:07.5, y1U1ASq94mY 18:59.0).
            Purpose::Arrange if to == Place::Hand && rest == Place::Bottom => {
                Said::chooses(one, Msg::prompt_look_hand_title(most))
            }
            Purpose::Arrange => Said::picks(of_them(to, false, most)),
            // Arena asks a "may" in its card's words. Where the view does not know which effect
            // asks, the title is the asker's name.
            // Modular's dies trigger says what it moves (`fCpA9w_6hI0 3:40.5`), without its source's
            // name (UI Conventions 14).
            Purpose::May if self.does == Does::Modular => {
                Said::may(Msg::prompt_may_modular_title())
            }
            Purpose::May if self.does == Does::PutCountersOnIt => Said::may(named(
                what,
                |what| Msg::prompt_may_put_counters_title(what),
                Msg::prompt_may_put_counters_unnamed(),
            )),
            Purpose::May if self.does == Does::ReturnPermanent => Said::may(named(
                what,
                |card| Msg::prompt_may_return_permanent_title(card),
                Msg::prompt_may_return_permanent_unnamed(),
            )),
            Purpose::May if self.does == Does::CopyThatSpell => {
                Said::may(Msg::prompt_may_copy_spell_title())
            }
            Purpose::May if self.does == Does::AnteTopCard => {
                Said::may(Msg::prompt_may_ante_title())
            }
            Purpose::May if let Does::RevealTop(n) = self.does => {
                Said::may(Msg::prompt_may_reveal_top_title(i64::from(n)))
            }
            // Arena answers Vincent Valentine's "you may transform it" with "Transform" and
            // "Decline" (`9NBkUDWlVXc` 34:48.0).
            Purpose::May if self.does == Does::Transform => Said {
                yes: Msg::prompt_may_transform_yes(),
                ..Said::may(named(
                    self.source,
                    |source| Msg::prompt_may_title(source),
                    Msg::prompt_may_unnamed(),
                ))
            },
            Purpose::May => Said::may(if let Some(what) = what {
                Msg::prompt_may_create_tokens_title(what)
            } else {
                named(
                    self.source,
                    |source| Msg::prompt_may_title(source),
                    Msg::prompt_may_unnamed(),
                )
            }),
            Purpose::MayShuffle => Said::may(Msg::prompt_may_shuffle_title()),
            Purpose::MayDraw => Said::may(Msg::prompt_may_draw_title(i64::from(self.count))),
            Purpose::MayExchangeLife => Said {
                subtitle: Msg::prompt_may_exchange_life_subtitle(
                    i64::from(self.count),
                    i64::from(self.most),
                ),
                ..Said::may(Msg::prompt_may_exchange_life_title())
            },
            // Composed, as the fight's question is: the asker and the permanent it would damage.
            Purpose::MayDamage => {
                let count = i64::from(self.count);
                Said::may(match (self.source, what) {
                    (Some(source), Some(card)) => Msg::prompt_may_damage_title(source, count, card),
                    _ => Msg::prompt_may_damage_unnamed(count),
                })
            }
            Purpose::Fight => Said::may(named(
                self.source,
                |card| Msg::prompt_may_fight_title(card),
                Msg::prompt_may_fight_unnamed(),
            )),
            // Arena puts another player's ability's name first, "(Boseiju, Who Endures)
            // Search your library for a land card with a basic land type?" (`gh2t8ZP9wXM
            // 29:28.5`); Vellum drops the name (UI Conventions 14).
            Purpose::MaySearch => Said::may(named(
                what,
                |what| Msg::prompt_may_search_title(what),
                Msg::prompt_may_search_unnamed(),
            )),
            Purpose::RevealFirstDraw => Said::may(Msg::prompt_reveal_first_draw_title()),
            Purpose::Miracle => Said::may(Msg::prompt_miracle_title()),
            // Composed. Arena answers an optional untap with Take Action and Decline
            // (`qF4GF-vfc8Y` 1:06:28.5). This is the same choice before combat damage.
            Purpose::AssignAsUnblocked => Said::may(Msg::prompt_assign_as_unblocked_title()),
            Purpose::Madness => Said {
                title: Msg::prompt_cast_offer_title(),
                subtitle: Msg::prompt_cast_offer_madness(),
                yes: Msg::prompt_cast_offer_confirm(),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            // Arena offers "Attack" and "Exert" on the attacker clicked in "Choose attackers."
            // (`3sEoP_s4DQE` 26:19.0, `5UHzpVvUkfI` 26:53.5).
            Purpose::Exert => Said {
                title: Msg::prompt_exert_title(),
                yes: Msg::prompt_exert_yes(),
                no: Msg::prompt_exert_no(),
                ..Said::default()
            },
            // Enlist's optional tap cost as a creature attacks (composed wording).
            Purpose::Enlist => Said::picks(Msg::prompt_enlist_title()).declining(),
            // Arena's Brawl asks "Move your commander to the command zone?" over Take Action
            // and Decline when a commander dies or is exiled (`woCWwYZ7hcs` 16:47.5), and names
            // the other zone when the move would put it into a hand or library, over that
            // zone and Command (`LnC4VDdzG6E` 49:07.0, 49:39.5).
            Purpose::CommandZone => match rest {
                Place::None => Said::may(Msg::prompt_command_zone_title()),
                Place::Hand => Said {
                    title: named(
                        self.source,
                        |card| Msg::prompt_command_zone_hand(card),
                        Msg::prompt_command_zone_hand_unnamed(),
                    ),
                    yes: Msg::prompt_command_zone_yes(),
                    no: Msg::prompt_command_zone_no_hand(),
                    ..Said::default()
                },
                _ => Said {
                    title: named(
                        self.source,
                        |card| Msg::prompt_command_zone_library(card),
                        Msg::prompt_command_zone_library_unnamed(),
                    ),
                    yes: Msg::prompt_command_zone_yes(),
                    no: Msg::prompt_command_zone_no_library(),
                    ..Said::default()
                },
            },
            Purpose::Move => {
                let card = card_in(self.from, self.others);
                let from = from_zone(self.from, self.others);
                // A card goes to its owner's hand, graveyard or library (CR 400.3: "If an
                // object would go to any library, graveyard, or hand other than its owner's,
                // it goes to its owner's corresponding zone.").
                let whose = if self.others {
                    Msg::prompt_whose_owners()
                } else {
                    Msg::prompt_whose_yours()
                };
                Said::may(match to {
                    Place::Exile => Msg::prompt_move_exile(card, from),
                    Place::Hand => Msg::prompt_move_hand(card, whose, from),
                    Place::Graveyard => Msg::prompt_move_graveyard(card, whose, from),
                    Place::Battlefield => Msg::prompt_move_battlefield(card, from),
                    Place::Top | Place::OnTop => Msg::prompt_move_top(card, whose, from),
                    Place::Bottom => Msg::prompt_move_bottom(card, whose, from),
                    Place::None => Msg::prompt_move_none(card, from),
                })
            }
            _ => return None,
        })
    }
}
