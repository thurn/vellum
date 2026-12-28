//! What an attachment enters attached to ([`crate::Rewrite::EntersAttachedToChosen`]).

use super::super::Ctx;
use super::super::filters::Kind;
use crate::filter::Filter;

impl Ctx {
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
