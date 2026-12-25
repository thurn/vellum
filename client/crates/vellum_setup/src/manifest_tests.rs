//! Checks the Windows application manifest embedded into `vellum_desktop`.

/// One start tag of the manifest: its name, its attributes, and the text that follows it.
struct Element {
    name: String,
    attributes: Vec<(String, String)>,
    text: String,
}

impl Element {
    fn attribute(&self, name: &str) -> Option<&str> {
        let found = self.attributes.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str())
    }
}

/// Reads every start tag of an XML document in order, skipping the prolog, end tags and
/// comments. The manifest has no entities or CDATA, so this is enough to check it.
fn parse(xml: &str) -> Vec<Element> {
    let mut elements: Vec<Element> = Vec::new();
    let mut rest = xml;
    while let Some(open) = rest.find('<') {
        if let Some(last) = elements.last_mut() {
            last.text.push_str(rest[..open].trim());
        }
        let close = rest[open..].find('>').expect("unterminated tag") + open;
        let tag = rest[open + 1..close].trim_end_matches('/').trim();
        rest = &rest[close + 1..];
        if tag.starts_with(['?', '/', '!']) {
            continue;
        }
        let (name, mut attrs) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
        let mut attributes = Vec::new();
        while let Some((key, after)) = attrs.split_once("=\"") {
            let (value, after) = after.split_once('"').expect("unterminated attribute");
            attributes.push((key.trim().to_owned(), value.to_owned()));
            attrs = after;
        }
        elements.push(Element {
            name: name.to_owned(),
            attributes,
            text: String::new(),
        });
    }
    elements
}

fn only<'a>(elements: &'a [Element], name: &str) -> &'a Element {
    let mut matching = elements.iter().filter(|element| element.name == name);
    let found = matching.next().unwrap_or_else(|| panic!("no <{name}>"));
    assert!(matching.next().is_none(), "more than one <{name}>");
    found
}

#[test]
fn manifest_declares_what_the_host_needs() {
    let xml = include_str!("../app.manifest");
    let elements = parse(xml);
    let level = only(&elements, "requestedExecutionLevel");
    assert_eq!(level.attribute("level"), Some("asInvoker"));
    // Windows 10 and 11 support, so Windows does not apply compatibility shims.
    let os = only(&elements, "supportedOS");
    assert_eq!(
        os.attribute("Id"),
        Some("{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}")
    );
    assert!(elements.iter().any(|e| e.name == "compatibility"));
    let long_paths = only(&elements, "longPathAware");
    assert_eq!(long_paths.text, "true");
    assert_eq!(
        long_paths.attribute("xmlns"),
        Some("http://schemas.microsoft.com/SMI/2016/WindowsSettings")
    );
    let code_page = only(&elements, "activeCodePage");
    assert_eq!(code_page.text, "UTF-8");
    assert_eq!(
        code_page.attribute("xmlns"),
        Some("http://schemas.microsoft.com/SMI/2019/WindowsSettings")
    );
    // Common Controls 6, so the startup error dialog uses the current visual style.
    let identity = only(&elements, "assemblyIdentity");
    assert_eq!(
        identity.attribute("name"),
        Some("Microsoft.Windows.Common-Controls")
    );
    assert_eq!(identity.attribute("version"), Some("6.0.0.0"));
    assert_eq!(
        identity.attribute("publicKeyToken"),
        Some("6595b64144ccf1df")
    );
    // DPI awareness is left to winit, which sets it at run time.
    assert!(!xml.contains("dpiAware"));
}
