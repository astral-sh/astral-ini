use std::cell::RefCell;
use std::env;
use std::io::BufReader;
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use astral_ini::{DefaultSection, Delimiters, Newlines, OptionNames};
use serde_json::{Value, json};

use crate::profile;

struct Oracle {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Oracle {
    fn start() -> Self {
        let python = env::var_os("ASTRAL_INI_PYTHON").unwrap_or_else(|| "python3".into());
        let mut child = Command::new(python)
            .arg("-u")
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("python_oracle.py"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("start Python ConfigParser oracle");
        let input = child.stdin.take().expect("oracle stdin is piped");
        let output = BufReader::new(child.stdout.take().expect("oracle stdout is piped"));
        Self {
            child,
            input,
            output,
        }
    }

    fn inspect(&mut self, request: &Value) -> Value {
        use std::io::{BufRead, Write};

        serde_json::to_writer(&mut self.input, request).expect("write request to Python oracle");
        writeln!(self.input).expect("terminate Python oracle request");
        self.input.flush().expect("flush Python oracle request");
        let mut response = String::new();
        let bytes = self
            .output
            .read_line(&mut response)
            .expect("read Python oracle response");
        assert_ne!(
            bytes, 0,
            "Python oracle exited before replying to {request}"
        );
        serde_json::from_str(&response).expect("Python oracle returned JSON")
    }
}

impl Drop for Oracle {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Compare Python-compatible profiles through one persistent Python process per fuzz worker.
pub(crate) fn compare(input: &str, lookups: &[(&str, &str)]) {
    thread_local! {
        static ORACLE: RefCell<Oracle> = RefCell::new(Oracle::start());
    }

    ORACLE.with(|oracle| {
        let mut oracle = oracle.borrow_mut();
        let profiles =
            profile::all().filter(|opts| opts.default_section == DefaultSection::Inherit);
        for options in profiles {
            let delimiters = match options.delimiters {
                Delimiters::Equals => "=",
                Delimiters::EqualsAndColon => "=:",
            };
            let request = json!({
                "input": input,
                "case_sensitive": options.option_names == OptionNames::Preserve,
                "delimiters": delimiters,
                "universal_newlines": options.newlines == Newlines::Universal,
                "lookups": lookups,
            });
            assert_eq!(
                profile::snapshot(input, options, lookups),
                oracle.inspect(&request),
                "{request}"
            );
        }
    });
}
