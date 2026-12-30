//! What an attachment enters attached to ([`crate::Rewrite::EntersAttachedToChosen`]) or is attached
//! to as it is turned face up ([`crate::Rewrite::MayAttachTo`]), and what a permanent gains if it
//! enters as a copy ([`crate::Rewrite::EnterAsCopyThenGain`]).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{self, list, with_article};
use crate::characteristics::Keywords;
use crate::filter::Filter;

impl Ctx {
    /// "As this Aura is turned face up, you may attach it to a creature."
    pub(super) fn turned_up_attached(&mut self, this: &str, among: Filter) -> String {
        let kind = Kind::Permanent;
        let to = with_article(&self.noun(among, kind).singular(kind));
        format!("as {this} is turned face up, you may attach it to {to}")
    }

    /// "[Copy of a card]. If you do, it gains haste until end of turn."
    pub(super) fn copy_then_gains(copy: &str, keywords: Keywords) -> Vec<String> {
        let keywords = list(&words::keywords(keywords), "and");
        let copy = copy.replacen("a copy of any ", "a copy of a ", 1);
        vec![
            copy,
            format!("if you do, it gains {keywords} until end of turn"),
        ]
    }

    /// "As this Equipment enters, choose a creature you control it could be attached to. If you do, it
    /// enters attached to that creature."
    pub(super) fn enters_attached(&mut self, this: &str, among: Filter) -> Vec<String> {
        let kind = Kind::Permanent;
        let what = self.noun(among, kind).singular(kind);
        let choose = self.controlled(1, among);
        vec![
            format!("as {this} enters, choose {choose} you control it could be attached to"),
            format!("if you do, it enters attached to that {what}"),
        ]
    }
}
