use std::borrow::Cow;
use std::iter::FusedIterator;

use indexmap::IndexMap;
use indexmap::map::Iter;
use rustc_hash::FxBuildHasher;

use crate::OptionNames;

pub(crate) type Properties<'input> = IndexMap<Cow<'input, str>, Cow<'input, str>, FxBuildHasher>;
type PropertyIter<'ini> = Iter<'ini, Cow<'ini, str>, Cow<'ini, str>>;
type Property<'ini> = <PropertyIter<'ini> as Iterator>::Item;

/// A read-only view of a section's local and inherited options.
///
/// Names and values borrow the document and can outlive this view.
///
/// ```
/// use astral_ini::Ini;
///
/// let ini = Ini::parse("[DEFAULT]\nx=1\ny=2\n[s]\nx=3\n")?;
/// assert_eq!(ini.defaults().get("x"), Some("1"));
/// let section = ini.section("s").expect("the input defines s");
/// assert!(section.into_iter().eq([("x", "3"), ("y", "2")]));
/// # Ok::<(), astral_ini::Error>(())
/// ```
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Section<'ini> {
    local: &'ini Properties<'ini>,
    defaults: Option<&'ini Properties<'ini>>,
    option_names: OptionNames,
}

impl<'ini> Section<'ini> {
    pub(crate) fn new(
        local: &'ini Properties<'ini>,
        defaults: Option<&'ini Properties<'ini>>,
        option_names: OptionNames,
    ) -> Self {
        Self {
            local,
            defaults,
            option_names,
        }
    }

    /// Look up an option, falling back to inherited defaults.
    ///
    /// Lookup preserves surrounding whitespace and uses the same [`OptionNames`]
    /// setting as parsing.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&'ini str> {
        let name = self.option_names.normalize(name);
        self.local
            .get(name.as_ref())
            .or_else(|| self.defaults?.get(name.as_ref()))
            .map(Cow::as_ref)
    }

    /// Iterate local options first, then defaults not overridden locally.
    /// Each group retains input order, matching Python's section proxy.
    #[inline]
    pub fn iter(&self) -> SectionIter<'ini> {
        // An empty section inherits every default without an override check.
        let (options, defaults) = match self.defaults {
            Some(defaults) if self.local.is_empty() => (defaults, None),
            defaults => (self.local, defaults),
        };
        SectionIter {
            local: self.local,
            remaining: options.iter(),
            defaults: defaults.map(Properties::iter).unwrap_or_default(),
        }
    }
}

impl<'ini> IntoIterator for Section<'ini> {
    type Item = (&'ini str, &'ini str);
    type IntoIter = SectionIter<'ini>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

impl<'ini> IntoIterator for &Section<'ini> {
    type Item = (&'ini str, &'ini str);
    type IntoIter = SectionIter<'ini>;

    #[inline]
    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// An iterator over option names and values in a [`Section`].
///
/// [`Iterator::count`] takes constant time if the section has no local options
/// or no defaults to inherit. Otherwise it checks each remaining default for
/// a local override.
#[derive(Debug, Clone)]
#[must_use]
pub struct SectionIter<'ini> {
    local: &'ini Properties<'ini>,
    remaining: PropertyIter<'ini>,
    defaults: PropertyIter<'ini>,
}

#[inline]
fn as_strs((name, value): Property<'_>) -> (&str, &str) {
    (name.as_ref(), value.as_ref())
}

#[inline]
fn inherited<'ini>(
    local: &'ini Properties<'ini>,
    defaults: impl Iterator<Item = Property<'ini>>,
) -> impl Iterator<Item = Property<'ini>> {
    defaults.filter(move |(name, _)| !local.contains_key(name.as_ref()))
}

impl<'ini> Iterator for SectionIter<'ini> {
    type Item = (&'ini str, &'ini str);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        self.remaining
            .next()
            .or_else(|| inherited(self.local, &mut self.defaults).next())
            .map(as_strs)
    }

    #[inline]
    fn count(self) -> usize {
        self.remaining.len() + inherited(self.local, self.defaults).count()
    }

    fn fold<B, F>(self, initial: B, f: F) -> B
    where
        F: FnMut(B, Self::Item) -> B,
    {
        self.remaining
            .chain(inherited(self.local, self.defaults))
            .map(as_strs)
            .fold(initial, f)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.remaining.len();
        (remaining, remaining.checked_add(self.defaults.len()))
    }
}

impl FusedIterator for SectionIter<'_> {}
