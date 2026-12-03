//! Public reader contracts for Python packaging inputs.

use astral_ini::{Delimiters, ErrorKind, Ini, Options};

#[test]
fn newline_modes() {
    let universal = Options::default().universal_newlines(true);
    for (input, string, file) in [
        ("[s]\nk=v", Ok(vec![("k", "v")]), Ok(vec![("k", "v")])),
        ("[s]\r\nk=v", Ok(vec![("k", "v")]), Ok(vec![("k", "v")])),
        ("[s]\rk=v", Ok(vec![]), Ok(vec![("k", "v")])),
        (
            "[s]\na\rb = v",
            Ok(vec![("a\rb", "v")]),
            Err((ErrorKind::InvalidLine, 2)),
        ),
        (
            "[s]\nk = a\rb = v",
            Ok(vec![("k", "a\rb = v")]),
            Ok(vec![("k", "a"), ("b", "v")]),
        ),
        (
            "[s]\nk = a\r\n  b\r  c",
            Ok(vec![("k", "a\nb\r  c")]),
            Ok(vec![("k", "a\nb\nc")]),
        ),
        (
            "[s]\nk=v\n\rb=w",
            Ok(vec![("k", "v\nb=w")]),
            Ok(vec![("k", "v"), ("b", "w")]),
        ),
        (
            "[s]\nk=v\r\r\n  continued",
            Ok(vec![("k", "v\ncontinued")]),
            Ok(vec![("k", "v\n\ncontinued")]),
        ),
        (
            "[s]\nk=1\rx=2\nk=3",
            Err((ErrorKind::DuplicateOption, 3)),
            Err((ErrorKind::DuplicateOption, 4)),
        ),
    ] {
        for (result, expected) in [
            (Ini::parse(input), &string),
            (Options::default().parse(input), &string),
            (universal.parse(input), &file),
        ] {
            let actual = result
                .as_ref()
                .map(|ini| ini.section("s").unwrap().iter().collect::<Vec<_>>())
                .map_err(|error| (error.kind(), error.line()));
            assert_eq!(&actual, expected, "{input:?}");
        }
    }
}

#[test]
fn entry_points() {
    let ini = Options::default()
        .case_sensitive(true)
        .delimiters(Delimiters::Equals)
        .parse("[console_scripts]\nTool=example:main\ntool=example:other\n")
        .unwrap();
    let scripts = ini.section("console_scripts").unwrap();
    assert_eq!(
        scripts.iter().collect::<Vec<_>>(),
        [("Tool", "example:main"), ("tool", "example:other")]
    );
    assert_eq!(scripts.get("TOOL"), None);
}

#[test]
fn inherited_defaults_and_multiline_values() {
    let ini = Ini::parse("[DEFAULT]\nShared=default\n[externally-managed]\nError: Use a virtual environment.\n\n See the documentation.\nShared=local\n[empty]\n").unwrap();
    assert_eq!(
        ini.get("externally-managed", "ERROR"),
        Some("Use a virtual environment.\n\nSee the documentation.")
    );
    assert_eq!(ini.get("externally-managed", "shared"), Some("local"));
    assert_eq!(ini.get("empty", "shared"), Some("default"));
    assert_eq!(ini.get("missing", "shared"), None);
    assert_eq!(
        ini.section("DEFAULT").unwrap().iter().collect::<Vec<_>>(),
        [("shared", "default")]
    );
}

#[test]
fn errors_preserve_python_precedence() {
    for (input, kind, line) in [
        ("name=example\n", ErrorKind::MissingSection, 1),
        ("[s]\ninvalid\na=1\nA=2\n", ErrorKind::DuplicateOption, 4),
        ("[s]\ninvalid\n[s]\n", ErrorKind::DuplicateSection, 3),
        ("[s]\ninvalid\nother invalid\n", ErrorKind::InvalidLine, 2),
    ] {
        let error = Ini::parse(input).unwrap_err();
        assert_eq!((error.kind(), error.line()), (kind, line));
        assert!(error.to_string().contains(&line.to_string()));
    }
}
