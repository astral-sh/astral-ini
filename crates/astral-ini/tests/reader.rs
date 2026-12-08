//! Public reader contracts for Python packaging inputs.

use astral_ini::{DefaultSection, Error, ErrorKind, Ini, Newlines, ParseOptions, Section};

#[test]
fn universal_newlines_are_opt_in() -> Result<(), Error> {
    let input = "[s]\r\nx=1\ry=2";
    assert_eq!(Ini::parse(input)?.get("s", "x"), Some("1\ry=2"));
    assert_eq!(
        Ini::parse_with(input, ParseOptions::default())?.get("s", "y"),
        None
    );

    let options = ParseOptions {
        newlines: Newlines::Universal,
        ..ParseOptions::default()
    };
    let file = Ini::parse_with(input, options)?;
    assert_eq!(file.get("s", "y"), Some("2"));
    Ok(())
}

#[test]
fn entry_points() {
    let input = "[console_scripts]\nTool=example:main\ntool=example:other\n";
    let ini = Ini::parse_with(input, ParseOptions::ENTRY_POINTS)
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
fn entry_points_reject_default_headers() {
    for (input, line) in [
        ("[DEFAULT]", 1),
        ("# comment\n\n[DEFAULT]\nTool=example:main\n", 3),
        ("[plugins]\nTool=example:main\n[DEFAULT]\n", 3),
        ("[plugins]\ninvalid\n[DEFAULT] trailing text\n", 3),
    ] {
        let error = Ini::parse_with(input, ParseOptions::ENTRY_POINTS)
            .expect_err("entry points reject [DEFAULT] headers");
        assert_eq!(
            error.kind(),
            ErrorKind::ForbiddenDefaultSection,
            "{input:?}"
        );
        assert_eq!(error.line(), line, "{input:?}");
        assert_eq!(
            error.to_string(),
            format!("[DEFAULT] section is not allowed at line {line}")
        );
    }
}

#[test]
fn reject_only_explicit_default_headers() -> Result<(), Error> {
    let options = ParseOptions {
        default_section: DefaultSection::Reject,
        ..ParseOptions::default()
    };
    let error = Ini::parse_with("[DEFAULT]\nx: first\n", options)
        .expect_err("the explicit header is forbidden");
    assert_eq!(error.kind(), ErrorKind::ForbiddenDefaultSection);

    let input = "[default]\nx: first\n  [DEFAULT]\n[ DEFAULT ]\ny=second\n";
    let ini = Ini::parse_with(input, options)?;
    assert_eq!(ini.get("default", "x"), Some("first\n[DEFAULT]"));
    assert_eq!(ini.get(" DEFAULT ", "y"), Some("second"));
    assert_eq!(ini.defaults().iter().next(), None);
    let defaults = ini.section("DEFAULT").expect("DEFAULT is always present");
    assert_eq!(defaults.iter().next(), None);
    Ok(())
}

#[test]
fn entry_points_can_opt_into_inheritance() -> Result<(), Error> {
    let options = ParseOptions {
        default_section: DefaultSection::Inherit,
        ..ParseOptions::ENTRY_POINTS
    };
    let ini = Ini::parse_with("[DEFAULT]\nTool=example:main\n[console_scripts]\n", options)?;
    assert_eq!(ini.get("console_scripts", "Tool"), Some("example:main"));
    assert_eq!(ini.get("console_scripts", "tool"), None);
    Ok(())
}

#[test]
fn entry_points_can_use_universal_newlines() -> Result<(), Error> {
    let options = ParseOptions {
        newlines: Newlines::Universal,
        ..ParseOptions::ENTRY_POINTS
    };
    let ini = Ini::parse_with("[plugins]\rGroup:Name=package:handler\r", options)?;
    assert_eq!(ini.get("plugins", "Group:Name"), Some("package:handler"));
    assert_eq!(ini.get("plugins", "group:name"), None);
    Ok(())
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
    let defaults = ini.defaults();
    assert_eq!(defaults.get("Shared"), Some("default"));
    assert_eq!(defaults.iter().collect::<Vec<_>>(), [("shared", "default")]);
}

#[test]
fn section_iterators_outlive_the_view() -> Result<(), Error> {
    let ini = Ini::parse("[s]\nlocal=1\nKey=2\n[DEFAULT]\nKEY=3\nshared=4\n[t]\n")?;
    let mut sections = ini.sections();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections.next_back().map(|(name, _)| name), Some("t"));
    let mut items = {
        let section: Section<'_> = ini.section("s").expect("the input defines s");
        assert!((&section).into_iter().eq(section));
        section.iter()
    };
    assert_eq!(items.next(), Some(("local", "1")));
    assert_eq!(items.next(), Some(("key", "2")));
    assert_eq!(items.next(), Some(("shared", "4")));
    assert_eq!(items.next(), None);
    assert_eq!(items.next(), None);
    let defaults = ini.section("DEFAULT").expect("DEFAULT is always present");
    assert!(defaults.iter().eq(ini.defaults()));
    Ok(())
}

#[test]
fn partially_consumed_iterators_still_skip_overridden_defaults() -> Result<(), Error> {
    let ini = Ini::parse("[s]\nShared=1\nb=2\n[DEFAULT]\nc=3\nshared=4\nd=5\n[empty]\n")?;
    let mut items = ini.section("s").expect("the input defines s").iter();
    let expected = [("shared", "1"), ("b", "2"), ("c", "3"), ("d", "5")];
    for (index, pair) in expected.iter().enumerate() {
        assert_eq!(items.clone().count(), expected.len() - index);
        let rest = items.clone().fold(Vec::new(), |mut rest, pair| {
            rest.push(pair);
            rest
        });
        assert_eq!(rest, expected[index..]);
        assert_eq!(items.next(), Some(*pair));
    }
    assert_eq!(items.count(), 0);

    let empty = ini.section("empty").expect("the input defines empty");
    let mut inherited = empty.iter();
    assert_eq!(inherited.size_hint(), (3, Some(3)));
    assert!(inherited.clone().eq(ini.defaults()));
    assert_eq!(inherited.next(), Some(("c", "3")));
    assert_eq!(inherited.count(), 2);
    Ok(())
}

#[test]
fn indentation_counts_unicode_characters() -> Result<(), Error> {
    let ini = Ini::parse("[s]\n\u{2003}x=1\n\t\n# comment\n\t\t2\n\ty=3\n\u{2003}z=4\n")?;
    let section = ini.section("s").expect("the input defines s");
    assert_eq!(
        section.iter().collect::<Vec<_>>(),
        [("x", "1\n\n2"), ("y", "3"), ("z", "4")]
    );
    Ok(())
}

#[test]
fn trailing_whitespace_is_trimmed_from_values_and_continuations() -> Result<(), Error> {
    let input = "[ s ] ignored \r\nkey : \tfirst\u{1c}\r\n  second\u{2003}\r\nempty = \t\r\n";
    for newlines in [Newlines::LfOrCrLf, Newlines::Universal] {
        let options = ParseOptions {
            newlines,
            ..ParseOptions::default()
        };
        let ini = Ini::parse_with(input, options)?;
        assert_eq!(ini.get(" s ", "key"), Some("first\nsecond"));
        assert_eq!(ini.get(" s ", "empty"), Some(""));
    }
    Ok(())
}

#[test]
fn errors_preserve_python_precedence() {
    for (input, kind, line) in [
        ("name=example\n", ErrorKind::MissingSection, 1),
        ("[s]\ninvalid\na=1\nA=2\n", ErrorKind::DuplicateOption, 4),
        ("[s]\n=1\n  =2\n", ErrorKind::DuplicateOption, 3),
        ("[s]\ninvalid\n[s]\n", ErrorKind::DuplicateSection, 3),
        ("[s]\n    a=1\ninvalid\n [s]\n", ErrorKind::InvalidLine, 3),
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
