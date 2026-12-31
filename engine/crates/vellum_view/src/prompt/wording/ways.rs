//! The lines above a card's casting or payment options. The words are messages of
//! `data/words/en-US/prompts-ways.ftl`, each with the recording it comes from.

use vellum_engine::card::Purpose;
use vellum_messages::Msg;
use vellum_protocol::prompt::WayCaption;

use crate::protocol::{CastingCost, CastingName, WayKeyword, card_label};

/// The name of the casting option `kind`, where Arena labels one.
fn cast_name(kind: CastingName) -> Option<Msg> {
    Some(match kind {
        CastingName::Kicker => Msg::prompt_way_kicker(),
        CastingName::StickerKicker => Msg::prompt_way_sticker_kicker(),
        CastingName::Offspring => Msg::prompt_way_offspring(),
        CastingName::Awaken => Msg::prompt_way_awaken(),
        CastingName::Impending => Msg::prompt_way_impending(),
        CastingName::Evoke => Msg::prompt_way_evoke(),
        CastingName::Dash => Msg::prompt_way_dash(),
        CastingName::Warp => Msg::prompt_way_warp(),
        CastingName::Miracle => Msg::prompt_way_miracle(),
        CastingName::Flashback => Msg::prompt_way_flashback(),
        CastingName::Madness => Msg::prompt_way_madness(),
        CastingName::Foretell => Msg::prompt_way_foretell(),
        CastingName::Blitz => Msg::prompt_way_blitz(),
        CastingName::Emerge => Msg::prompt_way_emerge(),
        CastingName::Bestow => Msg::prompt_way_bestow(),
        CastingName::Disturb => Msg::prompt_way_disturb(),
        CastingName::MoreThanMeetsTheEye => Msg::prompt_way_more_than_meets_the_eye(),
        CastingName::Retrace => Msg::prompt_way_retrace(),
        CastingName::Bargain => Msg::prompt_way_bargain(),
        CastingName::Teamwork => Msg::prompt_way_teamwork(),
        CastingName::Casualty => Msg::prompt_way_casualty(),
        CastingName::Buyback => Msg::prompt_way_buyback(),
        CastingName::Entwine => Msg::prompt_way_entwine(),
        CastingName::Multikicker => Msg::prompt_way_multikicker(),
        CastingName::Squad => Msg::prompt_way_squad(),
        CastingName::Gift => Msg::prompt_way_gift(),
        CastingName::Spectacle => Msg::prompt_way_spectacle(),
        CastingName::Surge => Msg::prompt_way_surge(),
        CastingName::WebSlinging => Msg::prompt_way_web_slinging(),
        CastingName::Sneak => Msg::prompt_way_sneak(),
        CastingName::JumpStart => Msg::prompt_way_jump_start(),
        CastingName::Mayhem => Msg::prompt_way_mayhem(),
        CastingName::Freerunning => Msg::prompt_way_freerunning(),
        CastingName::Prowl => Msg::prompt_way_prowl(),
        CastingName::BeamMeUp => Msg::prompt_way_beam_me_up(),
        CastingName::Harmonize => Msg::prompt_way_harmonize(),
        CastingName::Offering => Msg::prompt_way_offering(),
        CastingName::Cleave => Msg::prompt_way_cleave(),
        CastingName::Conspire => Msg::prompt_way_conspire(),
        CastingName::Behold => Msg::prompt_way_behold(),
        CastingName::Morph => Msg::prompt_way_morph(),
        CastingName::Megamorph => Msg::prompt_way_megamorph(),
        CastingName::Disguise => Msg::prompt_way_disguise(),
        // A cast without paying under a rule is an alternative cost (CR 118.9).
        CastingName::Alternative | CastingName::WithoutPaying | CastingName::ForLife => {
            Msg::prompt_way_alternative()
        }
        _ => return None,
    })
}

/// The chooser has room for one line per card even when their names cannot share a line.
pub(in crate::prompt) fn cast_captions(costs: &[CastingCost]) -> Vec<WayCaption> {
    let mut captions = Vec::new();
    for cost in costs {
        if cost.kind == CastingName::Alternative && cost.mana.contains('\n') {
            captions.extend(cast_caption(&CastingCost {
                kind: cost.kind,
                mana: String::new(),
            }));
            captions.extend(cost.mana.lines().map(|name| WayCaption {
                heading: Msg::default(),
                name: card_label(Some(name)),
                casting: None,
            }));
        } else {
            captions.extend(cast_caption(cost));
        }
    }
    captions
}

/// The title and subtitle of the choice between casting a card and casting it as an Omen.
pub(in crate::prompt) fn omen_words() -> (Msg, Msg) {
    (
        Msg::prompt_way_omen_title(),
        Msg::prompt_way_omen_subtitle(),
    )
}

/// Words above an alternate face, where Arena labels the casting option.
pub(in crate::prompt) fn cast_caption(cost: &CastingCost) -> Option<WayCaption> {
    // Composed: no recording shows a spell cast for energy. "Pay {E}" is said of energy as Arena's
    // question "Pay {E}?" says it, and has no "Cast With" over it, since it names no keyword.
    if cost.kind == CastingName::ForCounters {
        return Some(WayCaption {
            heading: Msg::default(),
            name: Msg::prompt_pay_cost_yes(cost.mana.as_str()),
            casting: Some(cost.clone()),
        });
    }
    Some(WayCaption {
        // Arena writes "Gift a Food" with no heading over it (`yL8aHeztXdY 20:15.7`).
        heading: if cost.kind == CastingName::Gift {
            Msg::default()
        } else {
            Msg::prompt_way_cast_with()
        },
        name: cast_name(cost.kind)?,
        casting: Some(cost.clone()),
    })
}

/// The mana option says whether the player sacrifices the permanent.
pub(in crate::prompt) fn mana_label(mana: &str, consumed: bool) -> Msg {
    if consumed {
        Msg::prompt_way_sacrifice_mana(mana)
    } else {
        Msg::prompt_way_tap_mana(mana)
    }
}

/// Arena labels tapping for waterbend as an alternate cost (`SN9QFe2kM4Y` 52:09).
pub(in crate::prompt) fn payment_caption(purpose: Purpose) -> (WayCaption, Msg) {
    let (heading, name, label) = if purpose == Purpose::Waterbend {
        let tap = Msg::prompt_way_tap_for_waterbend();
        (Msg::prompt_way_alternative(), tap.clone(), tap)
    } else {
        (
            Msg::prompt_way_pay_with(),
            Msg::prompt_way_improvise(),
            Msg::prompt_way_tap_for_improvise(),
        )
    };
    (
        WayCaption {
            heading,
            name,
            casting: None,
        },
        label,
    )
}

/// The line over a keyword's ability, in the choice of ways to use the card called `card`:
/// "Channel" (`RwKoGGUmw2k 36:22.5`), "Ninjutsu" (`0VsYGs88NXA 27:51.75`), "Attach" or
/// "Unattach" for reconfigure's two (`sybcO8S7x6A 15:32.83`), or over a special action the
/// card's own name
/// (`KjeB9GiU-3c 1:21:23.33`, over "Plot {1}{W}"), since the action's text says its keyword. No
/// recording shows foretell or suspend taken, which follow plot.
pub(in crate::prompt) fn keyword_caption(keyword: WayKeyword, card: &Msg) -> WayCaption {
    WayCaption {
        heading: Msg::default(),
        name: match keyword {
            WayKeyword::Channel => Msg::prompt_way_channel(),
            WayKeyword::Ninjutsu => Msg::prompt_candidate_ninjutsu(),
            WayKeyword::Attach => Msg::prompt_candidate_attach(),
            WayKeyword::Unattach => Msg::prompt_candidate_unattach(),
            WayKeyword::Plot | WayKeyword::Foretell | WayKeyword::Suspend | WayKeyword::Discard => {
                card.clone()
            }
        },
        casting: None,
    }
}
