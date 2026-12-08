# astral-ini

A high-performance INI parser designed for Python packaging.

> [!WARNING]
>
> This README was written by a human, but all code changes, PR summaries, and
> additional documentation were authored entirely by GPT-6 Astra in Codex.

## Benchmarks

| Parser             |  pip | Babel | setuptools | virtualenv | Requests setup.cfg |
| ------------------ | ---: | ----: | ---------: | ---------: | -----------------: |
| astral-ini         | 0.34 |  1.27 |       3.36 |       1.99 |               0.97 |
| configparser 3.2.0 | 2.06 |  9.26 |      34.34 |      17.97 |               5.98 |

<sub>Times in microseconds (µs);
[lower is better](https://github.com/astral-sh/astral-ini/blob/8fbda71fef28a5156f30fa561585430d5bf7787c/docs/performance.md).</sub>

## Example usage

Use `Ini` to read UTF-8 text and look up values. Names and values borrow the
input where possible.

For example, to read a package name from `setup.cfg`:

```rust
use astral_ini::Ini;

let ini = Ini::parse("[metadata]\nname = example\n")?;

assert_eq!(ini.get("metadata", "name"), Some("example"));
```

`Ini::parse` splits on LF and CRLF. To recognize bare CR as well, set
`newlines` to `Newlines::Universal` in `ParseOptions` and use `Ini::parse_with`.

`ParseOptions::ENTRY_POINTS` preserves option names, accepts only `=`
separators, and rejects `[DEFAULT]` headers in `entry_points.txt`, even when
the section is empty.

```rust
use astral_ini::{Ini, ParseOptions};

let input = "[console_scripts]\nHello = example:main\n";
let ini = Ini::parse_with(input, ParseOptions::ENTRY_POINTS)?;

assert_eq!(ini.get("console_scripts", "Hello"), Some("example:main"));
```

`Ini::parse` follows Python's `ConfigParser(interpolation=None)`, with
case-insensitive option names, strict duplicate detection, multiline values, and
`DEFAULT` inheritance. To reject `[DEFAULT]` headers, set `default_section`
to `DefaultSection::Reject` in `ParseOptions`.

Interpolation, writing, mutation, and merging multiple
files are outside its scope. See [conformance](docs/conformance.md) for the
supported Python behavior.

## License

astral-ini is licensed under either of

- Apache License, Version 2.0, ([LICENSE-APACHE](LICENSE-APACHE) or
  <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <https://opensource.org/licenses/MIT>)

at your option.

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in astral-ini by you, as defined in the Apache-2.0 license, shall be
dually licensed as above, without any additional terms or conditions.
