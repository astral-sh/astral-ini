//! Public reader contracts for Python packaging inputs.

use astral_ini::{Delimiters, Error, ErrorKind, Ini, Options};

#[test]
fn universal_newlines_are_opt_in() -> Result<(), Error> {
    let input = "[s]\r\nx=1\ry=2";
    let options = Options::default();
    assert_eq!(Ini::parse(input)?.get("s", "x"), Some("1\ry=2"));
    assert_eq!(options.parse(input)?.get("s", "y"), None);

    let file = options.universal_newlines(true).parse(input)?;
    assert_eq!(file.get("s", "y"), Some("2"));
    Ok(())
}

#[test]
fn entry_points() {
    let ini = Options::default()
        .case_sensitive(true)
        .delimiters(Delimiters::Equals)
        .parse("[console_scripts]\nTool=example:main\ntool=example:other\n")
        .expect("Tool and tool are distinct case-sensitive names");
    let scripts = ini
        .section("console_scripts")
        .expect("the input defines console_scripts");
    assert_eq!(
        scripts.iter().collect::<Vec<_>>(),
        [("Tool", "example:main"), ("tool", "example:other")]
    );
    assert_eq!(scripts.get("TOOL"), None);
}

#[test]
fn inherited_defaults_and_multiline_values() {
    let ini = Ini::parse(concat!(
        "[DEFAULT]\n",
        "Shared=default\n",
        "[externally-managed]\n",
        "Error: Use a virtual environment.\n\n",
        " See the documentation.\n",
        "Shared=local\n",
        "[empty]\n",
    ))
    .expect("a local option can override a default");
    assert_eq!(
        ini.get("externally-managed", "ERROR"),
        Some("Use a virtual environment.\n\nSee the documentation.")
    );
    assert_eq!(ini.get("externally-managed", "shared"), Some("local"));
    assert_eq!(ini.get("empty", "shared"), Some("default"));
    assert_eq!(ini.get("missing", "shared"), None);
    let defaults = ini.section("DEFAULT").expect("DEFAULT is always present");
    assert_eq!(defaults.iter().collect::<Vec<_>>(), [("shared", "default")]);
}

#[test]
fn errors_preserve_python_precedence() {
    for (input, kind, line) in [
        ("name=example\n", ErrorKind::MissingSection, 1),
        ("[s]\ninvalid\na=1\nA=2\n", ErrorKind::DuplicateOption, 4),
        ("[s]\n=1\n  =2\n", ErrorKind::DuplicateOption, 3),
        ("[s]\ninvalid\n[s]\n", ErrorKind::DuplicateSection, 3),
        ("[s]\ninvalid\nother invalid\n", ErrorKind::InvalidLine, 2),
    ] {
        let Err(error) = Ini::parse(input) else {
            panic!("accepted malformed input {input:?}");
        };
        assert_eq!((error.kind(), error.line()), (kind, line), "{input:?}");
        assert!(
            error.to_string().contains(&line.to_string()),
            "missing line number {line} in {error}"
        );
    }
}
