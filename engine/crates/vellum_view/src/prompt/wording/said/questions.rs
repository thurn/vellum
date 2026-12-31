//! Optional decisions and questions about moving an object between zones.

use vellum_engine::Zone;
use vellum_engine::card::{Place, Prompt, Purpose};
use vellum_messages::Msg;

use super::{Does, Holes, Said, from_zone, named};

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

impl Holes<'_> {
    /// A resolving effect that offers to sacrifice a set of permanents.
    pub(super) fn sacrifice_question(&self, count: u16) -> Said {
        // With mana as well, the whole cost is named before the pick.
        let title = match self.cost {
            Some(cost) => Msg::prompt_may_sacrifice_pay(cost),
            None => Msg::prompt_may_sacrifice_title(i64::from(count)),
        };
        Said::picks(title).declining()
    }

    /// A "may" with no question of its own: the upkeep action it offers, the tokens it would
    /// create, or else its asker.
    fn other_may(&self) -> Said {
        let what = self.what;
        Said::may(match what {
            Some(action) if self.does == Does::UpkeepAction => {
                Msg::prompt_may_upkeep_action_title(i64::from(self.count), action)
            }
            Some(what) => Msg::prompt_may_create_tokens_title(what),
            None => named(
                self.source,
                |source| Msg::prompt_may_title(source),
                Msg::prompt_may_unnamed(),
            ),
        })
    }

    /// The question a player can answer or decline, in the words of its effect.
    #[allow(clippy::too_many_lines, reason = "one arm for each question")]
    pub(super) fn optional_question(&self, purpose: Purpose) -> Said {
        let what = self.what;
        match purpose {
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
            Purpose::May if self.does == Does::ExileDrafted => Said::may(named(
                what,
                |card| Msg::prompt_may_exile_drafted_title(card),
                Msg::prompt_may_exile_drafted_unnamed(),
            )),
            Purpose::May if self.does == Does::AnteTopCard => {
                Said::may(Msg::prompt_may_ante_title())
            }
            Purpose::May if self.does == Does::RevealDefendersHand => {
                Said::may(Msg::prompt_may_reveal_defenders_hand_title())
            }
            Purpose::May if let Does::RevealTop(n) = self.does => {
                Said::may(Msg::prompt_may_reveal_top_title(i64::from(n)))
            }
            // Arena names the permanent and offers Transform and Decline (9NBkUDWlVXc 41:48.75).
            Purpose::May if self.does == Does::Transform => Said {
                yes: Msg::prompt_may_transform_yes(),
                ..Said::may(named(
                    what,
                    |card| Msg::prompt_may_transform_title(card),
                    Msg::prompt_may_transform_unnamed(),
                ))
            },
            Purpose::May if self.does == Does::Convert => Said::may(named(
                what,
                |card| Msg::prompt_may_convert_title(card),
                Msg::prompt_may_convert_unnamed(),
            )),
            Purpose::May => self.other_may(),
            Purpose::MayShuffle => Said::may(Msg::prompt_may_shuffle_title()),
            Purpose::MayVoteAgain => Said::may(Msg::prompt_may_vote_again_title()),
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
            Purpose::Miracle => match self.cost {
                Some(cost) => Said {
                    yes: Msg::prompt_candidate_with_miracle(cost),
                    ..Said::may(Msg::prompt_miracle_title())
                },
                None => Said::may(Msg::prompt_miracle_title()),
            },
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
            _ => unreachable!("expected an optional question"),
        }
    }

    /// A question about moving the named or shown card to a zone.
    pub(super) fn zone_question(&self, prompt: &Prompt) -> Said {
        let [to, rest] = prompt.places;
        match prompt.purpose {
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
                    // A labelled pile is no place a card moves to.
                    Place::None | Place::LeftPile | Place::RightPile => {
                        Msg::prompt_move_none(card, from)
                    }
                })
            }
            _ => unreachable!("expected a question about moving a card"),
        }
    }
}
