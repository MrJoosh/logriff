use clap::{error::ErrorKind, Parser};
use logriff::{
    aggregator::aggregate,
    cli::{validate_args, Args},
    formatter::format_output,
    stat_generator::generate_stats,
    types::{Output, ParseError, Stats},
};
use std::{
    io::{self, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    // TODO: parse flags, stream input, apply filters, aggregate metrics, and emit output.
    // See README.md for the full CLI specification and output formats.
    let args = match Args::try_parse() {
        Ok(args) => args,
        Err(err) => match err.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                let _ = err.print();
                return ExitCode::SUCCESS;
            }
            _ => {
                eprintln!("{}", err);
                return ExitCode::FAILURE;
            }
        },
    };

    if let Err(msg) = validate_args(&args) {
        eprintln!("{msg}");
        return ExitCode::FAILURE;
    };

    let stats: Stats = match generate_stats(&args.file, &args) {
        Ok(stats) => stats,
        Err(err) => match err {
            ParseError::Io(_) => {
                eprintln!("{}", err);
                return ExitCode::from(2);
            }
            ParseError::Strict {
                line: _,
                message: _,
            } => {
                eprintln!("{}", err);
                return ExitCode::from(3);
            }
        },
    };

    let output_data: Output = aggregate(&stats, &args.top_routes);

    let output: String = match format_output(output_data, args.format) {
        Ok(output) => output,
        Err(err) => {
            eprintln!("{}", err);
            return ExitCode::from(99);
        }
    };

    ExitCode::from(emit_output(
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
        &output,
    ))
}

fn emit_output(stdout: &mut impl Write, stderr: &mut impl Write, output: &str) -> u8 {
    match writeln!(stdout, "{output}") {
        Ok(()) => 0,
        Err(err) => {
            let _ = writeln!(stderr, "{err}");
            2
        }
    }
}

#[cfg(test)]
mod test_main {
    use crate::emit_output;
    use std::io;

    #[test]
    fn write_failure_maps_to_exit_code_2() {
        let mut stdout = BrokenWriter;
        let mut stderr = Vec::new();
        assert_eq!(emit_output(&mut stdout, &mut stderr, "foo"), 2);
        assert!(String::from_utf8(stderr).unwrap().contains("pipe"));
    }

    #[test]
    fn emit_output_writes_text_and_newline() {
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        assert_eq!(emit_output(&mut stdout, &mut stderr, "foo"), 0);
        assert_eq!(stdout, b"foo\n");
        assert_eq!(stderr, b"")
    }

    struct BrokenWriter;
    impl io::Write for BrokenWriter {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}
