//! A module can use the same Fluent keys as any other module or the core. Each
//! translation has its own bundle, including its own terms and message references.

use std::sync::{Arc, OnceLock};

use fluent_bundle::FluentArgs;

use crate::bundle::{self, Bundle};
use crate::locale::LocaleOps;
use crate::{Core, ENGLISH};

/// The compiled Fluent files of one module, validated by its build script.
#[derive(Clone, Copy, Debug)]
pub struct ModuleWords {
    /// The stable module id used by its generated messages.
    pub module: &'static str,
    /// File names and contents for an exact language tag, or an empty slice if absent.
    pub files: fn(&str) -> &'static [(&'static str, &'static str)],
}

pub(crate) struct ModuleBundles {
    source: ModuleWords,
    local: OnceLock<Option<Bundle>>,
    english: OnceLock<Option<Bundle>>,
}

impl ModuleBundles {
    pub(crate) fn new(source: ModuleWords) -> Self {
        Self {
            source,
            local: OnceLock::new(),
            english: OnceLock::new(),
        }
    }

    fn load(&self, locale: &str, ops: &Arc<LocaleOps>) -> Option<Bundle> {
        let files = (self.source.files)(locale);
        if files.is_empty() {
            return None;
        }
        let files = files
            .iter()
            .map(|&(name, text)| (name.to_owned(), text.to_owned()));
        let language = locale.parse().expect("Words already validated the locale");
        // Treat a broken translation like a missing one so English remains available.
        bundle::bundle(language, ops, files).ok()
    }

    pub(crate) fn format(&self, core: &Core, id: &str, args: &FluentArgs) -> Option<String> {
        if core.locale != ENGLISH
            && let Some(local) = self
                .local
                .get_or_init(|| self.load(&core.locale, &core.ops))
            && let Some(text) = bundle::format(local, id, args)
        {
            return Some(text);
        }
        let english = self
            .english
            .get_or_init(|| self.load(ENGLISH, &core.english_ops));
        bundle::format(english.as_ref()?, id, args)
    }
}
