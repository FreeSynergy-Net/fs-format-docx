//! The content types of an Office Open XML package (`[Content_Types].xml`): which type each part has.
//!
//! Pattern: Value Object read by a small strict scanner – the part has already passed the guard (UTF-8, no document type, no
//! entity), so it holds only `<Default Extension=".." ContentType=".."/>` and `<Override PartName=".." ContentType=".."/>` tags
//! that matter here. A value with an `&` (an entity) or a tag that does not close is refused: a package that needs those is not one
//! this reader lists.

/// What a package says about the types of its parts.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ContentTypes {
    /// `(extension in lower case, type)`.
    defaults: Vec<(String, String)>,
    /// `(part name with its leading slash, type)`.
    overrides: Vec<(String, String)>,
}

/// The value of attribute `name` in the text of a tag.
fn attribute(tag: &str, name: &str) -> Option<String> {
    let mut rest = tag;
    while let Some(at) = rest.find(name) {
        let before = rest[..at].chars().last();
        let after = &rest[at + name.len()..];
        rest = after;
        if before.is_some_and(|c| !c.is_whitespace()) {
            continue;
        }
        let after = after.trim_start().strip_prefix('=')?.trim_start();
        let quote = after.chars().next().filter(|c| *c == '"' || *c == '\'')?;
        let value = &after[1..];
        let end = value.find(quote)?;
        return Some(value[..end].to_owned());
    }
    None
}

impl ContentTypes {
    /// Reads the text of `[Content_Types].xml`; `None` when it holds a value with an entity or a tag that does not close.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut types = Self::default();
        let mut rest = text;
        while let Some(at) = rest.find('<') {
            let tag = &rest[at + 1..];
            let end = tag.find('>')?;
            let (head, body) = (&tag[..end], &tag[..end]);
            rest = &tag[end + 1..];
            let kind = head.split_whitespace().next().unwrap_or_default();
            if kind != "Default" && kind != "Override" {
                continue;
            }
            let content = attribute(body, "ContentType")?;
            let key = attribute(
                body,
                if kind == "Default" {
                    "Extension"
                } else {
                    "PartName"
                },
            )?;
            if content.contains('&') || key.contains('&') {
                return None;
            }
            if kind == "Default" {
                types
                    .defaults
                    .push((key.trim_start_matches('.').to_ascii_lowercase(), content));
            } else {
                types.overrides.push((key, content));
            }
        }
        Some(types)
    }

    /// Whether any type names a macro: a macro-enabled document, a `VBA` project or an `ActiveX` control, whatever the parts are called.
    #[must_use]
    pub fn is_macro_capable(&self) -> bool {
        self.defaults
            .iter()
            .chain(&self.overrides)
            .any(|(_, kind)| {
                let kind = kind.to_ascii_lowercase();
                kind.contains("macroenabled")
                    || kind.contains("vbaproject")
                    || kind.contains("activex")
            })
    }

    /// The type of the part `name` (no leading slash): its override, else the default of its extension.
    #[must_use]
    pub fn type_of(&self, name: &str) -> Option<&str> {
        let part = format!("/{name}");
        if let Some((_, kind)) = self.overrides.iter().find(|(p, _)| *p == part) {
            return Some(kind);
        }
        let extension = name.rsplit_once('.')?.1.to_ascii_lowercase();
        self.defaults
            .iter()
            .find(|(e, _)| *e == extension)
            .map(|(_, kind)| kind.as_str())
    }
}
