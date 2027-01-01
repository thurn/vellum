//! The words of the arranging, paying, declaring and choosing purposes, as messages.
//!
//! These are the purposes that [`Holes::said`] words after the picks and looks of `said.rs`.
//! Each string is an entry of `data/words/en-US/prompts-purposes.ftl`, whose comment above it
//! holds the recording it comes from or says it is composed.

use vellum_card::DieAdjustmentPayment;
use vellum_card::prompt::PileConsequence;
use vellum_engine::card::{Part, Place, Prompt, Purpose};
use vellum_engine::state::CounterKind;
use vellum_messages::Msg;

use super::said::Said;
use super::{Does, Holes};

impl Holes<'_> {
    /// The words of a purpose that `moved` does not word. The mana wheel has no words.
    pub(super) fn said_purposes(&self, prompt: &Prompt) -> Said {
        let Prompt {
            purpose,
            part,
            most,
            places: [to, rest],
            ..
        } = *prompt;
        let count = i64::from(self.count);
        // The title of a payment of mana, which has none to name where the cost is no mana.
        let pay_title = || {
            self.cost
                .map_or_else(Msg::prompt_pay_cost_unnamed, Msg::prompt_pay_cost_title)
        };
        match purpose {
            Purpose::CombatDamage => Said {
                decline: Msg::prompt_done(),
                counted: Msg::prompt_done(),
                ..Said::arranges(Msg::prompt_combat_damage_title())
            },
            Purpose::TriggerOrder => Said {
                subtitle: Msg::prompt_trigger_order_subtitle(),
                ..Said::arranges(Msg::prompt_trigger_order_title())
            },
            Purpose::CopyTargetOrder => Said {
                subtitle: Msg::prompt_copy_target_order_subtitle(),
                ..Said::arranges(Msg::prompt_copy_target_order_title())
            },
            // The top cards of another player's library, dealt out as a scry's are.
            Purpose::Scry if self.others => Said {
                subtitle: Msg::prompt_fateseal_many_subtitle(),
                ..Said::arranges(Msg::prompt_fateseal_many_title())
            },
            Purpose::Scry => Said {
                subtitle: Msg::prompt_scry_subtitle(),
                ..Said::arranges(Msg::prompt_scry_title())
            },
            Purpose::Surveil => Said {
                subtitle: Msg::prompt_surveil_subtitle(),
                ..Said::arranges(Msg::prompt_surveil_title())
            },
            Purpose::Separate => Said {
                // The usual line says which pile is face down, where here both are.
                subtitle: if prompt.exiles_a_pile() {
                    Msg::prompt_separate_revealed()
                } else {
                    Msg::prompt_separate_subtitle()
                },
                ..Said::arranges(Msg::prompt_separate_title())
            },
            Purpose::BlockerPile => Said {
                confirm: Msg::prompt_submit_alone(),
                ..Said::arranges(Msg::prompt_blocker_pile())
            },
            Purpose::SeparateRevealed => Said {
                subtitle: Msg::prompt_separate_revealed(),
                ..Said::arranges(Msg::prompt_separate_title())
            },
            Purpose::ChoosePile | Purpose::ChooseRevealedPile => Said {
                title: Msg::prompt_choose_pile_title(),
                subtitle: match self.what {
                    Some(attacker) if prompt.labelled_attacker().is_some() => {
                        Msg::prompt_choose_pile_attacker(attacker)
                    }
                    _ if prompt.exiles_a_pile() => Msg::prompt_choose_pile_exile(),
                    _ => match prompt.pile_consequence() {
                        Some(PileConsequence::Sacrifice) => Msg::prompt_choose_pile_sacrifice(),
                        Some(PileConsequence::Destroy) => Msg::prompt_choose_pile_destroy(),
                        Some(PileConsequence::Attack) => Msg::prompt_choose_pile_attack(),
                        Some(PileConsequence::Block) => Msg::prompt_choose_pile_block(),
                        None => Msg::prompt_choose_pile_subtitle(),
                    },
                },
                confirm: Msg::prompt_choose_pile_confirm(),
                ..Said::default()
            },
            Purpose::ExiledPiles => Said {
                title: Msg::prompt_choose_pile_title(),
                subtitle: match prompt.part {
                    Part::First => Msg::prompt_choose_pile_face_up(),
                    _ => Msg::prompt_choose_pile_subtitle(),
                },
                confirm: Msg::prompt_choose_pile_confirm(),
                ..Said::default()
            },
            Purpose::PutBack if matches!(to, Place::Bottom) => {
                Said::arranges(Msg::prompt_put_back_bottom())
            }
            Purpose::PutBack => Said::arranges(Msg::prompt_put_back_top(i64::from(most))),
            Purpose::Repeat => Said {
                title: Msg::prompt_repeat_title(),
                // "Double the life stakes with each flip": the question names the next stakes.
                subtitle: if count > 0 {
                    Msg::prompt_repeat_stakes(count)
                } else {
                    Msg::default()
                },
                yes: Msg::prompt_repeat_yes(),
                no: Msg::prompt_repeat_no(),
                ..Said::default()
            },
            Purpose::Fateseal => Said {
                title: Msg::prompt_fateseal_title(),
                yes: Msg::prompt_answer_bottom(),
                no: Msg::prompt_answer_top(),
                ..Said::default()
            },
            Purpose::TopOrBottom => Said {
                title: self.source.map_or_else(
                    Msg::prompt_top_or_bottom_unnamed,
                    Msg::prompt_top_or_bottom_title,
                ),
                yes: if count > 1 {
                    Msg::prompt_answer_from_top(count)
                } else {
                    Msg::prompt_answer_top()
                },
                no: Msg::prompt_answer_bottom(),
                ..Said::default()
            },
            Purpose::Mutate => Said {
                // The two cards stand beside the buttons, so the question matters more than the
                // spell's name.
                title: Msg::prompt_mutate_title(),
                yes: Msg::prompt_mutate_yes(),
                no: Msg::prompt_mutate_no(),
                ..Said::default()
            },
            // Arena titles both choices with the keyword and its number (`HZqIS7wFshc` 9:03.5,
            // `nvFECVD1Sfg` 21:05.5). The answers are the chooser's options
            // (`counters_or_tokens`).
            Purpose::Fabricate => Said {
                title: Msg::prompt_fabricate_title(i64::from(most)),
                ..Said::default()
            },
            Purpose::Endure => Said {
                title: Msg::prompt_endure_title(i64::from(most)),
                ..Said::default()
            },
            // The heading of a chooser of one ability face out of two.
            Purpose::Riot => Said {
                title: Msg::prompt_riot_title(),
                ..Said::default()
            },
            Purpose::PutOrRemoveCounter => Said {
                title: Msg::prompt_modes_title(1),
                ..Said::default()
            },
            // Unleash's counter, and graft's move, name the counter kind `most`
            // indexes; both are composed.
            Purpose::EntryCounter => Said::may(Msg::prompt_entry_counter_title(counter_name(most))),
            Purpose::Graft => Said::may(Msg::prompt_graft_title(counter_name(most))),
            // Composed: tribute, asked of the opponent, names its number.
            Purpose::Tribute => Said {
                title: Msg::prompt_tribute_title(count),
                yes: Msg::prompt_tribute_yes(),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            // Composed: the view names the player and the source (`word_selection`).
            Purpose::DamageSource => {
                let instruction =
                    prompt
                        .source_restriction()
                        .map_or_else(Msg::prompt_damage_source, |filter| {
                            Msg::prompt_restricted_source(vellum_card_text::render_damage_source(
                                filter,
                            ))
                        });
                match self.source {
                    Some(name) => Said {
                        subtitle: instruction,
                        ..Said::picks(Msg::prompt_source_title(name))
                    },
                    None => Said::picks(instruction),
                }
            }
            Purpose::MayPrevent => Said::may(Msg::prompt_may_prevent_you(count)),
            Purpose::MayTakeDamage => Said::may(Msg::prompt_may_take_damage_title(count)),
            Purpose::DamageShare => Said {
                title: Msg::prompt_damage_share_unnamed(count),
                confirm: Msg::prompt_submit_alone(),
                ..Said::default()
            },
            Purpose::SkipStep => Said {
                title: Msg::prompt_skip_step_title(),
                yes: Msg::prompt_skip_step_skip(count),
                no: Msg::prompt_skip_step_keep(),
                ..Said::default()
            },
            // The answers say that a yes uses the effect up.
            Purpose::SpendAnyType => Said {
                title: Msg::prompt_spend_any_type_title(),
                yes: Msg::prompt_spend_any_type_use(),
                no: Msg::prompt_spend_any_type_keep(),
                ..Said::default()
            },
            // Composed: the two kinds are the two buttons.
            Purpose::ChooseLandOrNonland => Said {
                title: Msg::prompt_choose_land_or_nonland_title(),
                yes: Msg::prompt_choose_land_or_nonland_land(),
                no: Msg::prompt_choose_land_or_nonland_nonland(),
                ..Said::default()
            },
            // Composed: the two results are the two buttons.
            Purpose::KeepFlip => Said {
                title: Msg::prompt_keep_flip_title(),
                yes: if most == 1 {
                    Msg::prompt_keep_flip_heads()
                } else {
                    Msg::prompt_keep_flip_won()
                },
                no: if most == 1 {
                    Msg::prompt_keep_flip_tails()
                } else {
                    Msg::prompt_keep_flip_lost()
                },
                ..Said::default()
            },
            // Composed: the guess, asked of the opponent, names the chosen kind.
            Purpose::GuessTopCardKind => Said {
                title: if most == 1 {
                    Msg::prompt_guess_top_card_land_title()
                } else {
                    Msg::prompt_guess_top_card_nonland_title()
                },
                yes: Msg::prompt_guess_top_card_yes(),
                no: Msg::prompt_guess_top_card_no(),
                ..Said::default()
            },
            // Composed: the view names the card (`named_guess`).
            Purpose::GuessCardInHand => Said::may(Msg::prompt_guess_card_in_hand_unnamed()),
            Purpose::MayRevealHand => Said::may(if most == 1 {
                Msg::prompt_may_reveal_hand_draw_title()
            } else {
                Msg::prompt_may_reveal_hand_title()
            }),
            Purpose::FlipAgain => Said::may(Msg::prompt_flip_again_title()),
            // Composed: the two sides of the mana value threshold are the chooser's options.
            Purpose::GuessManaValue => Said {
                title: Msg::prompt_guess_mana_value_title(),
                ..Said::default()
            },
            // Composed: the dice are the chooser's options.
            Purpose::IgnoreDie => Said {
                title: Msg::prompt_modes_title(1),
                subtitle: Msg::prompt_ignore_die_yours(),
                ..Said::default()
            },
            Purpose::PlayPermission => Said {
                decline: Msg::prompt_play_permission_other(),
                ..Said::picks(Msg::prompt_play_permission_title())
            },
            Purpose::DieModifier => Said::picks(Msg::prompt_die_modifier()).declining(),
            Purpose::AdjustDie => Said {
                title: Msg::prompt_modes_title(1),
                subtitle: match prompt.adjusts_die_for() {
                    Some(DieAdjustmentPayment::RemoveCounter(kind)) => {
                        Msg::prompt_adjust_die_counter(kind.name())
                    }
                    _ => Msg::prompt_adjust_die_life(count),
                },
                ..Said::default()
            },
            Purpose::DieDirection => Said {
                title: Msg::prompt_modes_title(1),
                subtitle: Msg::prompt_die_direction_subtitle(),
                ..Said::default()
            },
            // Composed: the stored dice are the chooser's options.
            Purpose::RerollStoredDice => Said {
                title: Msg::prompt_reroll_stored(),
                ..Said::default()
            },
            Purpose::ExchangeDie => Said {
                title: Msg::prompt_modes_title(1),
                subtitle: Msg::prompt_exchange_die_which_roll(),
                ..Said::default()
            },
            Purpose::ExchangeBaseStat => Said {
                title: Msg::prompt_modes_title(1),
                subtitle: Msg::prompt_exchange_die_which_stat(),
                ..Said::default()
            },
            Purpose::Sector => Said::chooses(
                1,
                self.what
                    .map_or_else(Msg::prompt_sector_subtitle, Msg::prompt_sector_assign),
            ),
            Purpose::Explore => Said {
                subtitle: Msg::prompt_explore_subtitle(),
                yes: Msg::prompt_explore_yes(),
                no: Msg::prompt_explore_no(),
                ..Said::arranges(Msg::prompt_explore_title())
            },
            // Paying a counterspell's tax uses the suggested mana (G-0349Izc0U 12:04.5). Mana
            // and life paid together, as "Ward—{2}, Pay 2 life." asks, name both.
            Purpose::UnlessPays => Said {
                title: match self.cost {
                    Some(cost) if count > 0 => Msg::prompt_pay_cost_and_life(cost, count),
                    _ => pay_title(),
                },
                // A yes to "unless you waterbend {2}" opens the payment, where its player picks
                // what to tap, so it does not say the cost pays itself.
                yes: match self.cost {
                    Some(cost) if most > 0 && part != Part::Ability => {
                        Msg::prompt_pay_cost_yes(cost)
                    }
                    _ => Msg::prompt_auto_pay(),
                },
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            // "Unless you discard your hand", with no card in it.
            Purpose::MayPay
                if count == 0 && self.cost.is_none() && matches!(to, Place::Graveyard) =>
            {
                Said {
                    title: Msg::prompt_may_pay_discard_hand(),
                    ..Said::default()
                }
            }
            // Cards discarded as the whole cost.
            Purpose::MayPay
                if count > 0 && self.cost.is_none() && matches!(to, Place::Graveyard) =>
            {
                Said {
                    title: Msg::prompt_may_pay_discard_alone(count),
                    ..Said::default()
                }
            }
            // Cards exiled from the payer's graveyard as the whole cost.
            Purpose::MayPay if count > 0 && self.cost.is_none() => Said {
                title: Msg::prompt_may_pay_exile_alone(count),
                ..Said::default()
            },
            // Mana, and cards discarded with it.
            Purpose::MayPay if count > 0 && matches!(to, Place::Graveyard) => Said {
                title: Msg::prompt_may_pay_discard_title(count, self.cost.unwrap_or("{0}")),
                yes: Msg::prompt_may_pay_exile_yes(),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            // Mana, and cards exiled from the payer's graveyard with it.
            Purpose::MayPay if count > 0 => Said {
                title: match self.source.filter(|_| self.does == Does::Transform) {
                    Some(source) => Msg::prompt_may_pay_exile_transform(
                        count,
                        self.cost.unwrap_or("{0}"),
                        source,
                    ),
                    None => Msg::prompt_may_pay_exile_title(count, self.cost.unwrap_or("{0}")),
                },
                yes: Msg::prompt_may_pay_exile_yes(),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            Purpose::MayPay => Said {
                title: Msg::prompt_pay_cost_optional(self.cost.unwrap_or("{0}")),
                yes: Msg::prompt_auto_pay(),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            // "Ward—Get five poison counters." Only that asks to pay poison, which is got.
            Purpose::PayCounters if most == CounterKind::Poison as u16 => {
                Said::may(Msg::prompt_get_counters_title(self.cost.unwrap_or("{0}")))
            }
            Purpose::PayCounters => {
                Said::may(Msg::prompt_pay_counters_title(self.cost.unwrap_or("{0}")))
            }
            Purpose::RemoveCounters => Said::may(Msg::prompt_remove_counters_title(
                self.cost.unwrap_or("{0}"),
            )),
            Purpose::PayLife => Said {
                title: Msg::prompt_pay_life_title(count),
                yes: Msg::prompt_pay_life_yes(count),
                no: Msg::prompt_pay_life_no(),
                ..Said::default()
            },
            // The no names the end of the library it puts the card asked about on, where it
            // puts one there.
            Purpose::UnlessPaysLife => Said {
                title: Msg::prompt_unless_pays_life_title(count),
                yes: Msg::prompt_unless_pays_life_yes(count),
                no: match rest {
                    Place::Top | Place::OnTop => Msg::prompt_unless_pays_life_top(),
                    Place::Bottom => Msg::prompt_unless_pays_life_bottom(),
                    _ => Msg::prompt_decline(),
                },
                ..Said::default()
            },
            Purpose::UnlessDiscardsAtRandom => Said {
                title: Msg::prompt_unless_discards_at_random_title(count),
                yes: Msg::prompt_unless_discards_at_random_yes(),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            Purpose::UnlessMills => Said {
                title: Msg::prompt_unless_mills_title(count),
                yes: Msg::prompt_unless_mills_yes(count),
                no: Msg::prompt_decline(),
                ..Said::default()
            },
            Purpose::X => Said {
                title: Msg::prompt_x_title(),
                confirm: Msg::prompt_x_confirm(),
                ..Said::default()
            },
            Purpose::PayAnyCounters => Said {
                title: self.cost.map_or_else(
                    Msg::prompt_pay_any_counters_unnamed,
                    Msg::prompt_pay_any_counters_title,
                ),
                confirm: Msg::prompt_pay_any_counters_confirm(0),
                ..Said::default()
            },
            Purpose::PayAnyLife => Said {
                title: Msg::prompt_pay_any_life_title(),
                confirm: Msg::prompt_pay_any_life_confirm(0),
                ..Said::default()
            },
            Purpose::PayUpTo => Said {
                subtitle: (prompt.joined_total()).map_or_else(Msg::default, |total| {
                    Msg::prompt_pay_up_to_total(i64::from(total))
                }),
                // "Any amount of mana" is so many payments of {1}.
                title: if prompt.cost == vellum_engine::card::ManaCost::generic(1) {
                    Msg::prompt_pay_up_to_mana()
                } else {
                    (self.cost)
                        .map_or_else(Msg::prompt_pay_up_to_unnamed, Msg::prompt_pay_up_to_title)
                },
                confirm: Msg::prompt_decline(),
                ..Said::default()
            },
            // Submit takes the player picked, and Decline takes nobody.
            Purpose::AssistHelper => Said {
                title: Msg::prompt_assist_helper(),
                confirm: Msg::prompt_submit_alone(),
                counted: Msg::prompt_submit_alone(),
                decline: Msg::prompt_decline(),
                ..Said::default()
            },
            Purpose::AssistPay => Said {
                title: Msg::prompt_assist_pay_title(),
                confirm: Msg::prompt_assist_pay_confirm(0),
                ..Said::default()
            },
            Purpose::BidLife => Said {
                title: match prompt.count.checked_sub(1) {
                    Some(high) => Msg::prompt_bid_life_title(i64::from(high)),
                    None => Msg::prompt_bid_life_opening(),
                },
                confirm: Msg::prompt_bid_life_confirm(0),
                ..Said::default()
            },
            // Composed: a guess of the number another player chose in secret (`most` marks it).
            Purpose::ChooseNumber => Said {
                title: if most == 1 {
                    Msg::prompt_choose_number_guess_title()
                } else {
                    Msg::prompt_choose_number_title()
                },
                confirm: Msg::prompt_submit_alone(),
                ..Said::default()
            },
            Purpose::ReadAhead => Said {
                title: Msg::prompt_read_ahead_title(),
                subtitle: Msg::prompt_read_ahead_subtitle(),
                ..Said::default()
            },
            Purpose::PutCounters => Said {
                title: Msg::prompt_put_counters_unnamed(counter_name(prompt.most)),
                confirm: Msg::prompt_put_counters_confirm(0),
                ..Said::default()
            },
            Purpose::PhyrexianCost => Said {
                title: Msg::prompt_phyrexian_cost_title(),
                subtitle: Msg::prompt_phyrexian_cost_subtitle(),
                confirm: Msg::prompt_done(),
                ..Said::default()
            },
            Purpose::Replicate => Said {
                title: Msg::prompt_replicate_title(),
                confirm: Msg::prompt_replicate_confirm(0),
                ..Said::default()
            },
            Purpose::PayMoreForCounters => Said {
                title: Msg::prompt_pay_more_for_counters_title(),
                confirm: Msg::prompt_pay_more_for_counters_confirm(0),
                ..Said::default()
            },
            Purpose::RepeatedCost => Said {
                title: Msg::prompt_repeated_cost_title(),
                subtitle: Msg::prompt_repeated_cost_subtitle(vellum_card_text::mana_text(
                    prompt.cost,
                )),
                confirm: Msg::prompt_repeated_cost_confirm(0),
                ..Said::default()
            },
            Purpose::Multikicker => Said {
                title: Msg::prompt_multikicker_title(),
                confirm: Msg::prompt_multikicker_confirm(0),
                ..Said::default()
            },
            Purpose::RemoveCountersForReduction => Said {
                title: Msg::prompt_remove_counters_for_reduction_title(),
                confirm: Msg::prompt_remove_counters_for_reduction_confirm(0),
                ..Said::default()
            },
            Purpose::Squad => Said {
                title: Msg::prompt_squad_title(),
                confirm: Msg::prompt_squad_confirm(0),
                ..Said::default()
            },
            Purpose::PlayOrDraw => Said {
                title: Msg::prompt_play_or_draw_title(),
                ..Said::default()
            },
            Purpose::Mulligan => Said {
                title: Msg::prompt_mulligan_title(),
                ..Said::default()
            },
            // The play of a card hideaway exiled (`SN9QFe2kM4Y 28:26.0`, `jD7VqaT8VC8 41:50.0`).
            Purpose::CastOffer if self.does == Does::PlayCard => Said {
                title: Msg::prompt_play_offer_title(),
                subtitle: Msg::prompt_play_offer_subtitle(),
                confirm: Msg::prompt_cast_offer_confirm(),
                decline: Msg::prompt_decline(),
                ..Said::default()
            },
            // The card a player discovers goes to their hand when they do not cast it, and the
            // button says so (`92KeSu_ByBg` 23:32.5).
            Purpose::CastOffer if self.does == Does::Discover => Said {
                title: Msg::prompt_cast_offer_title(),
                subtitle: Msg::prompt_discover_offer_subtitle(),
                confirm: Msg::prompt_cast_offer_confirm(),
                decline: Msg::prompt_discover_offer_decline(),
                ..Said::default()
            },
            // A defeated Siege's offer to cast its back face. Composed: no recording shows a
            // battle defeated, so this is the Siege's sentence (CR 310.12b) asked as Arena asks
            // "Cast the exiled card without paying its mana cost?" under "Select Card to Cast",
            // with Decline (`_R14oAqrau4 7:26.0`, `xYJSoAit4X8 9:37.5`). The Siege's printed
            // line is reminder text, which the asker's-sentence subtitle (`decide.rs`) skips.
            Purpose::CastOffer if self.does == Does::Siege => Said {
                title: Msg::prompt_cast_offer_title(),
                subtitle: Msg::prompt_cast_offer_transformed(),
                confirm: Msg::prompt_cast_offer_confirm(),
                decline: Msg::prompt_decline(),
                ..Said::default()
            },
            // The subtitle is the asker's own sentence where its text has one (`decide.rs`).
            Purpose::CastOffer => Said {
                title: Msg::prompt_cast_offer_title(),
                subtitle: Msg::prompt_cast_offer_subtitle(),
                confirm: Msg::prompt_cast_offer_confirm(),
                decline: Msg::prompt_decline(),
                ..Said::default()
            },
            Purpose::CastEncodedCopy => Said {
                title: Msg::prompt_cast_offer_title(),
                subtitle: Msg::prompt_cast_encoded_copy_unnamed(),
                confirm: Msg::prompt_cast_offer_confirm(),
                decline: Msg::prompt_decline(),
                ..Said::default()
            },
            Purpose::Act => Said {
                title: Msg::prompt_act_title(),
                subtitle: Msg::prompt_act_subtitle(),
                ..Said::default()
            },
            Purpose::Color if self.does == Does::ChooseCommanderColor => Said {
                subtitle: self.source.map_or_else(
                    Msg::prompt_color_entry_unnamed,
                    Msg::prompt_color_entry_named,
                ),
                ..Said::picks(Msg::prompt_color_entry_title())
            },
            Purpose::Color if self.does == Does::ChooseColor => Said {
                subtitle: Msg::prompt_color_entry_unnamed(),
                ..Said::picks(Msg::prompt_color_entry_title())
            },
            Purpose::Color => Said::picks(Msg::prompt_color_title()),
            Purpose::ColorOrColorless => Said::picks(Msg::prompt_color_or_colorless_title()),
            Purpose::ArtifactOrColor => Said::picks(Msg::prompt_artifact_or_color_title()),
            Purpose::CreatureType => Said::picks(Msg::prompt_creature_type_title()),
            Purpose::PlaneswalkerType => Said::picks(Msg::prompt_planeswalker_type_title()),
            // Arena shows just the instruction across the table (jD7VqaT8VC8 16:32.5).
            Purpose::ChoosePlayer => Said {
                subtitle: if self.does == Does::ChooseOpponent {
                    Msg::prompt_choose_opponent_unnamed()
                } else {
                    Msg::prompt_choose_player_unnamed()
                },
                ..Said::picks(Msg::default())
            },
            Purpose::BasicLandType => Said {
                subtitle: Msg::prompt_basic_land_type_unnamed(),
                ..Said::picks(Msg::prompt_basic_land_type_title())
            },
            Purpose::NonbasicLandType => Said {
                subtitle: Msg::prompt_nonbasic_land_type_unnamed(),
                ..Said::picks(Msg::prompt_nonbasic_land_type_title())
            },
            Purpose::LandType => Said {
                subtitle: Msg::prompt_land_type_unnamed(),
                ..Said::picks(Msg::prompt_land_type_title())
            },
            Purpose::Parity => Said {
                subtitle: Msg::prompt_parity_unnamed(),
                ..Said::picks(Msg::prompt_parity_title())
            },
            Purpose::Direction => Said {
                subtitle: Msg::prompt_direction_unnamed(),
                ..Said::picks(Msg::prompt_direction_title())
            },
            Purpose::CardType => Said {
                subtitle: Msg::prompt_card_type_unnamed(),
                ..Said::picks(Msg::prompt_card_type_title())
            },
            Purpose::CardName | Purpose::CardNameOfKind => {
                Said::arranges(Msg::prompt_card_name_title())
            }
            Purpose::Wish => Said::picks(Msg::prompt_wish_title()),
            Purpose::Companion => Said::picks(Msg::prompt_companion_title()),
            Purpose::OpeningHand => Said {
                title: Msg::prompt_opening_hand_title(),
                subtitle: Msg::prompt_opening_hand_subtitle(),
                confirm: Msg::prompt_opening_hand_submit(),
                counted: Msg::prompt_opening_hand_submit(),
                decline: Msg::prompt_opening_hand_submit(),
                ..Said::default()
            },
            Purpose::AssignDivided => Said::may(Msg::prompt_assign_divided_title()),
            Purpose::AssignToDefender => {
                Said::picks(Msg::prompt_assign_to_defender_title()).declining()
            }
            Purpose::ReplaceCreatureType => Said::picks(Msg::prompt_replace_creature_type_title()),
            Purpose::NewCreatureType => Said::picks(Msg::prompt_new_creature_type_title()),
            Purpose::ReplaceWord => Said::picks(Msg::prompt_replace_word_title()),
            Purpose::NewWord => Said::picks(Msg::prompt_new_word_title()),
            Purpose::DivideDamage => Said {
                title: self.what.map_or_else(
                    Msg::prompt_divide_damage_unnamed,
                    Msg::prompt_divide_damage_title,
                ),
                confirm: Msg::prompt_submit_alone(),
                ..Said::default()
            },
            Purpose::DistributeCounters => Said {
                title: self.what.map_or_else(
                    Msg::prompt_distribute_counters_unnamed,
                    Msg::prompt_distribute_counters_title,
                ),
                confirm: Msg::prompt_submit_alone(),
                ..Said::default()
            },
            Purpose::Mana | Purpose::Waterbend => Said {
                title: pay_title(),
                auto: Msg::prompt_auto_pay(),
                ..Said::default()
            },
            Purpose::Crew if self.does == Does::CastWithPower => Said {
                auto: Msg::prompt_auto_pay(),
                ..Said::picks(Msg::prompt_teamwork_title(count))
            },
            // Crew offers Cancel and Submit even after enough power is picked (4KQXE9AfCUs 27:44).
            Purpose::Crew => Said::picks(Msg::prompt_crew_title(count)),
            // Arena titles the saddle payment "Saddle 3" (`3sEoP_s4DQE` 54:08.0); the pick is crew's.
            Purpose::Saddle => Said {
                auto: Msg::prompt_auto_pay(),
                ..Said::picks(Msg::prompt_saddle_title(count))
            },
            // One title stands over every candidate, and some may station with their power.
            Purpose::Station if self.does == Does::StationNotByPower => {
                Said::picks(Msg::prompt_station_unnumbered())
            }
            Purpose::Station => Said::picks(Msg::prompt_station_title()),
            // Composed: the instruction's own words. "Decline" is on this pick alone, where
            // attaching is optional.
            Purpose::AttachWhich => Said::picks(
                self.what
                    .map_or_else(Msg::prompt_attach_which_unnamed, |what| {
                        Msg::prompt_attach_which_title(what)
                    }),
            )
            .declining(),
            // "You may attach it to a creature you control" can be declined.
            Purpose::AttachTo if self.optional => {
                Said::picks(Msg::prompt_attach_to_unnamed()).declining()
            }
            Purpose::AttachTo => Said::picks(Msg::prompt_attach_to_unnamed()),
            // Composed: "Choose a white Dragon." for each color in turn.
            Purpose::ChooseOfColor => Said::picks(
                self.what
                    .map_or_else(|| Msg::prompt_choose_title(1), Msg::prompt_choose_of_color),
            ),
            // Composed: "Put a shield counter on a Fish." for each kind in turn.
            Purpose::PutCounterOn => {
                let counter = format!("{} counter", counter_name(prompt.count));
                let counter = vellum_card_text::with_article(&counter);
                Said::picks(match self.what {
                    Some(what) => Msg::prompt_put_counter_on_title(counter, what),
                    None => Msg::prompt_put_counter_on_unnamed(counter),
                })
            }
            Purpose::Convoke => Said {
                title: Msg::prompt_convoke_title(),
                auto: Msg::prompt_auto_pay(),
                ..Said::default()
            },
            Purpose::Improvise => Said {
                title: Msg::prompt_improvise_title(),
                auto: Msg::prompt_auto_pay(),
                ..Said::default()
            },
            Purpose::Delve => Said {
                subtitle: Msg::prompt_delve_subtitle(),
                ..Said::picks(Msg::prompt_delve_title())
            },
            Purpose::Attack => Said {
                title: match part {
                    Part::Aim => Msg::prompt_attack_aim(),
                    _ => Msg::prompt_attack_title(),
                },
                confirm: Msg::prompt_attack_picked(),
                counted: Msg::prompt_attack_picked(),
                decline: Msg::prompt_attack_decline(),
                auto: Msg::prompt_attack_auto(),
                ..Said::default()
            },
            Purpose::Block => Said {
                title: match part {
                    Part::Aim => Msg::prompt_block_aim(),
                    _ => Msg::prompt_block_title(),
                },
                confirm: Msg::prompt_block_picked(),
                counted: Msg::prompt_block_picked(),
                decline: Msg::prompt_block_decline(),
                ..Said::default()
            },
            // Composed: Arena has no stickers. The end is offered from the start.
            Purpose::ChooseSheets => Said {
                title: Msg::prompt_choose_sheets(),
                confirm: Msg::prompt_done(),
                counted: Msg::prompt_done(),
                decline: Msg::prompt_done(),
                ..Said::default()
            },
            Purpose::RerollDice => Said {
                title: Msg::prompt_reroll_dice(),
                subtitle: Msg::prompt_pay_cost_title(crate::protocol::mana_text(prompt.cost)),
                ..Said::default()
            },
            Purpose::StickerObject => Said::picks(Msg::prompt_sticker_object()),
            Purpose::KeepStickers => Said::picks(Msg::prompt_keep_stickers()),
            Purpose::OfferToUse => Said::picks(Msg::prompt_offer_to_use()),
            Purpose::ChooseSticker => Said {
                title: Msg::prompt_choose_sticker(),
                ..Said::default()
            },
            Purpose::NamePosition => Said {
                title: Msg::prompt_name_position(),
                ..Said::default()
            },
            Purpose::ChooseLetter => Said {
                title: Msg::prompt_choose_letter(),
                ..Said::default()
            },
            // The mana wheel has no words.
            _ => Said::default(),
        }
    }
}

/// The name of the counter kind at `index` of [`CounterKind::ALL`], as "+1/+1".
pub(super) fn counter_name(index: u16) -> &'static str {
    CounterKind::ALL
        .get(usize::from(index))
        .map_or("+1/+1", |kind| kind.name())
}

impl Said {
    /// A pick headed by how many to take, `n`, over what to do with them.
    pub(super) fn chooses(n: i64, subtitle: Msg) -> Said {
        Said {
            subtitle,
            ..Said::picks(Msg::prompt_choose_title(n))
        }
    }
}
