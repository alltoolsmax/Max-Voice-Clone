use std::collections::HashMap;
use std::fmt::Display;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    Vi,
    En,
}

/// settings.json key of the chosen language.
pub const SAVED_KEY: &str = "ui_language";

impl Lang {
    /// In this order on the language menu; `lang as usize` indexes `ALL` (and the flag images loaded from it).
    pub const ALL: [Lang; 2] = [Lang::Vi, Lang::En];

    pub fn code(self) -> &'static str {
        match self {
            Lang::Vi => "vi",
            Lang::En => "en",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Lang::Vi => "Tiếng Việt",
            Lang::En => "English",
        }
    }

    pub fn flag(self) -> &'static [u8] {
        match self {
            Lang::Vi => include_bytes!("../assets/flags/vi.png"),
            Lang::En => include_bytes!("../assets/flags/en.png"),
        }
    }

    pub(crate) fn source(self) -> &'static str {
        match self {
            Lang::Vi => include_str!("../locales/vi.json"),
            Lang::En => include_str!("../locales/en.json"),
        }
    }

    pub fn from_code(code: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|lang| lang.code() == code)
    }

    /// The language of a system locale such as `vi-VN` or `en_US.UTF-8`; Vietnamese when it is not English.
    pub fn from_locale(locale: &str) -> Lang {
        let language = locale.split(['-', '_', '.']).next().unwrap_or("").to_ascii_lowercase();
        if language == "en" { Lang::En } else { Lang::Vi }
    }

    /// The plural category of `n` in this language (CLDR cardinal rules for whole numbers).
    pub fn plural(self, n: u64) -> &'static str {
        match self {
            Lang::En if n == 1 => "one",
            _ => "other",
        }
    }
}

pub struct Texts {
    pub lang: Lang,
    own: HashMap<String, String>,
    english: HashMap<String, String>,
}

impl Texts {
    pub fn new(lang: Lang) -> Self {
        let read = |lang: Lang| serde_json::from_str(lang.source()).unwrap_or_default();
        Texts { lang, own: read(lang), english: read(Lang::En) }
    }

    pub fn get(&self, key: &str) -> String {
        self.own.get(key).or_else(|| self.english.get(key)).cloned().unwrap_or_else(|| key.to_owned())
    }
}

static CURRENT: RwLock<Option<Arc<Texts>>> = RwLock::new(None);

#[cfg(test)]
thread_local! {
    static THREAD: std::cell::RefCell<Option<Arc<Texts>>> = const { std::cell::RefCell::new(None) };
}

/// `lang` for this thread's texts only, so a test can switch languages beside the others.
#[cfg(test)]
pub fn set_for_thread(lang: Lang) {
    THREAD.with_borrow_mut(|t| *t = Some(Arc::new(Texts::new(lang))));
}

fn texts() -> Arc<Texts> {
    #[cfg(test)]
    if let Some(texts) = THREAD.with_borrow(Option::clone) {
        return texts;
    }
    if let Some(texts) = CURRENT.read().unwrap_or_else(|e| e.into_inner()).clone() {
        return texts;
    }
    let texts = Arc::new(Texts::new(Lang::En));
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(texts.clone());
    texts
}

/// Switches every text to `lang`, Rune's own labels and its CJK font choice included.
pub fn set(lang: Lang) {
    *CURRENT.write().unwrap_or_else(|e| e.into_inner()) = Some(Arc::new(Texts::new(lang)));
    rune::text::set_language(Some(lang.code()));
    rune::labels::set_locale(lang.code());
}

pub fn lang() -> Lang {
    texts().lang
}

static FOLLOWS_SYSTEM: AtomicBool = AtomicBool::new(true);

/// The system's language, English if it is none of ours.
pub fn system() -> Lang {
    sys_locale::get_locale().map_or(Lang::En, |l| Lang::from_locale(&l))
}

pub fn follows_system() -> bool {
    FOLLOWS_SYSTEM.load(Ordering::Relaxed)
}

/// The language at start: `MAXVOICE_LANG`, else the saved choice, else Vietnamese (Max Voice Clone).
pub fn chosen(saved: Option<&str>) -> Lang {
    if let Ok(forced) = std::env::var("MAXVOICE_LANG") {
        return Lang::from_locale(&forced);
    }
    let saved = saved.and_then(Lang::from_code);
    FOLLOWS_SYSTEM.store(false, Ordering::Relaxed);
    saved.unwrap_or(Lang::Vi)
}

/// `None` follows the system's language.
pub fn choose(choice: Option<Lang>) {
    FOLLOWS_SYSTEM.store(choice.is_none(), Ordering::Relaxed);
    set(choice.unwrap_or_else(system));
}

pub fn t(key: &str) -> String {
    texts().get(key)
}

/// `key`'s text with each `{name}` replaced.
pub fn tf(key: &str, args: &[(&str, &dyn Display)]) -> String {
    fill(t(key), args)
}

/// The form of `key` for `n` (`key.one`, `key.few`, `key.many` or `key.other`), with `{n}` and each `{name}` replaced.
pub fn tn(key: &str, n: u64, args: &[(&str, &dyn Display)]) -> String {
    let texts = texts();
    let form = format!("{key}.{}", texts.lang.plural(n));
    let text = if texts.own.contains_key(&form) {
        texts.get(&form)
    } else {
        let english = format!("{key}.{}", Lang::En.plural(n));
        texts.english.get(&english).cloned().unwrap_or_else(|| texts.get(&format!("{key}.other")))
    };
    fill(text.replace("{n}", &n.to_string()), args)
}

/// A text made again each time it is drawn, so a language switch reaches it too.
#[derive(Clone)]
pub struct Said(Arc<dyn Fn() -> String + Send + Sync>);

impl Said {
    pub fn new(make: impl Fn() -> String + Send + Sync + 'static) -> Self {
        Self(Arc::new(make))
    }

    pub fn key(key: &'static str) -> Self {
        Self::new(move || t(key))
    }

    /// A name or a text from outside the app: the same in every language.
    pub fn plain(text: impl Into<String>) -> Self {
        let text: Arc<str> = text.into().into();
        Self::new(move || text.to_string())
    }

    pub fn get(&self) -> String {
        (self.0)()
    }

    pub fn is_empty(&self) -> bool {
        self.get().is_empty()
    }
}

impl From<String> for Said {
    fn from(text: String) -> Self {
        Self::plain(text)
    }
}

impl From<&str> for Said {
    fn from(text: &str) -> Self {
        Self::plain(text)
    }
}

impl Default for Said {
    fn default() -> Self {
        Self::plain("")
    }
}

impl std::fmt::Debug for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.get())
    }
}

impl PartialEq for Said {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

impl Eq for Said {}

impl Display for Said {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.get())
    }
}

fn fill(mut text: String, args: &[(&str, &dyn Display)]) -> String {
    for (name, value) in args {
        text = text.replace(&format!("{{{name}}}"), &value.to_string());
    }
    text
}

/// Rune's own words (a text field's menu, the macOS menu bar) in the app's language.
pub fn name_rune_labels() {
    use rune::labels::Label;
    rune::labels::set_labels(|label| {
        Some(match label {
            Label::Cut => t("rune.cut"),
            Label::Copy => t("rune.copy"),
            Label::Paste => t("rune.paste"),
            Label::SelectAll => t("rune.select_all"),
            Label::Undo => t("rune.undo"),
            Label::Redo => t("rune.redo"),
            Label::LearnSpelling => t("rune.learn_spelling"),
            Label::NoGuesses => t("rune.no_guesses"),
            Label::Spellcheck => t("rune.spellcheck"),
            Label::SpellcheckLanguages => t("rune.spellcheck_languages"),
            Label::Minimize => t("rune.minimize"),
            Label::Close => t("rune.close"),
            Label::Services => t("rune.services"),
            Label::HideOthers => t("rune.hide_others"),
            Label::ShowAll => t("rune.show_all"),
            Label::About(app) => tf("rune.about", &[("app", &app)]),
            Label::Hide(app) => tf("rune.hide", &[("app", &app)]),
            Label::Quit(app) => tf("rune.quit", &[("app", &app)]),
            _ => return None,
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(lang: Lang) -> HashMap<String, String> {
        serde_json::from_str(lang.source()).unwrap_or_else(|e| panic!("{}: {e}", lang.code()))
    }

    fn base(key: &str) -> Option<&str> {
        ["one", "few", "many", "other"].into_iter().find_map(|form| key.strip_suffix(&format!(".{form}")))
    }

    #[test]
    fn every_language_has_every_text() {
        let english = read(Lang::En);
        let plain = |texts: &HashMap<String, String>| -> Vec<String> {
            let mut keys: Vec<String> = texts.keys().filter(|k| base(k).is_none()).cloned().collect();
            keys.sort();
            keys
        };
        for lang in Lang::ALL {
            let own = read(lang);
            assert_eq!(plain(&own), plain(&english), "{}", lang.code());
            assert!(own.values().all(|text| !text.trim().is_empty()), "{}", lang.code());
        }
    }

    #[test]
    fn every_language_has_the_plural_forms_it_uses() {
        let english = read(Lang::En);
        let mut bases: Vec<&str> = english.keys().filter_map(|k| base(k)).collect();
        bases.sort();
        bases.dedup();
        for lang in Lang::ALL {
            let own = read(lang);
            let forms: Vec<&str> = (0..200).map(|n| lang.plural(n)).collect();
            for key in &bases {
                for form in &forms {
                    assert!(own.contains_key(&format!("{key}.{form}")), "{key}.{form} in {}", lang.code());
                }
                for k in own.keys().filter(|k| base(k) == Some(key)) {
                    assert!(
                        forms.iter().any(|f| k.ends_with(&format!(".{f}"))),
                        "{k} in {} is never used",
                        lang.code()
                    );
                }
            }
            assert!(own.keys().filter_map(|k| base(k)).all(|b| bases.contains(&b)), "{}", lang.code());
        }
    }

    #[test]
    fn placeholders_match_english() {
        let names = |text: &str| -> Vec<String> {
            let mut names: Vec<String> = text
                .split('{')
                .skip(1)
                .filter_map(|rest| rest.split_once('}').map(|(name, _)| name.to_owned()))
                .collect();
            names.sort();
            names.dedup();
            names
        };
        let english = read(Lang::En);
        for lang in Lang::ALL {
            for (key, text) in read(lang) {
                let model = english.get(&key).or_else(|| english.get(&format!("{}.other", base(&key).unwrap_or(&key))));
                let mut want = names(model.unwrap_or_else(|| panic!("{key} in {} is not in English", lang.code())));
                let mut got = names(&text);
                want.retain(|n| n != "n");
                got.retain(|n| n != "n");
                assert_eq!(got, want, "{key} in {}", lang.code());
            }
        }
    }

    /// Every `t("…")`, `tf("…")` and `tn("…")` key in the sources, with whether it is a plural.
    fn used_keys() -> Vec<(String, bool)> {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap().flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    out.push(std::fs::read_to_string(&path).unwrap());
                }
            }
        }
        let mut sources = Vec::new();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut sources);
        let mut keys = Vec::new();
        for source in &sources {
            for (call, plural) in [("t(", false), ("tf(", false), ("tn(", true), ("Said::key(", false)] {
                for (at, _) in source.match_indices(call) {
                    let before = source[..at].chars().next_back();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let Some(rest) = source[at + call.len()..].trim_start().strip_prefix('"') else { continue };
                    let key = &rest[..rest.find('"').unwrap()];
                    if key.contains('.') && !key.contains(' ') {
                        keys.push((key.to_owned(), plural));
                    }
                }
            }
        }
        keys.sort();
        keys.dedup();
        keys
    }

    #[test]
    fn every_key_in_the_code_has_a_text_and_every_text_is_used() {
        let english = read(Lang::En);
        let used = used_keys();
        for (key, plural) in &used {
            let found = if *plural { english.contains_key(&format!("{key}.other")) } else { english.contains_key(key) };
            assert!(found, "{key} is used but has no English text");
        }
        for key in english.keys() {
            let name = base(key).unwrap_or(key);
            assert!(used.iter().any(|(k, _)| k == name), "{key} is never used");
        }
    }

    #[test]
    fn plural_rules() {
        assert_eq!([0, 1, 2].map(|n| Lang::En.plural(n)), ["other", "one", "other"]);
        assert_eq!([0, 1, 2].map(|n| Lang::Vi.plural(n)), ["other", "other", "other"]);
    }

    #[test]
    fn locales_map_to_languages() {
        assert_eq!(Lang::from_locale("vi-VN"), Lang::Vi);
        assert_eq!(Lang::from_locale("en_US.UTF-8"), Lang::En);
        assert_eq!(Lang::from_locale("sv-SE"), Lang::Vi);
    }

    #[test]
    fn missing_text_falls_back_to_english_then_the_key() {
        let texts = Texts::new(Lang::Vi);
        assert_eq!(texts.get("no.such.key"), "no.such.key");
    }
}
