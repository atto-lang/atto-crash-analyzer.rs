mod input;
use std::io;
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}

use std::collections::BTreeMap;
fn hex(s: &str, line: usize) -> Result<u64, String> {
    s.strip_prefix("0x")
        .and_then(|s| u64::from_str_radix(s, 16).ok())
        .ok_or_else(|| format!("line {line}: invalid hexadecimal value"))
}
fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let mut symbols = BTreeMap::new();
    let mut frames = Vec::new();
    for (line, f) in rows(input) {
        match f.as_slice() {
            ["symbol", start, size, name] => {
                let start = hex(start, line)?;
                let size = hex(size, line)?;
                let end = start
                    .checked_add(size)
                    .filter(|_| size > 0)
                    .ok_or_else(|| format!("line {line}: invalid symbol size"))?;
                if symbols.insert(start, (end, *name)).is_some() {
                    return Err(format!("line {line}: repeated start"));
                }
            }
            ["frame", addr] => frames.push(hex(addr, line)?),
            _ => return Err(format!("line {line}: invalid record")),
        }
    }
    let mut previous_end = 0;
    for (&start, &(end, _)) in &symbols {
        if start < previous_end {
            return Err("overlapping symbol ranges".into());
        }
        previous_end = end;
    }
    let mut output = String::new();
    for pc in frames {
        if let Some((&start, &(end, name))) = symbols
            .range(..=pc)
            .next_back()
            .filter(|(_, row)| pc < row.0)
        {
            debug_assert!(pc < end);
            output.push_str(&format!("{pc:#x} {name}+{:#x}\n", pc - start));
        } else {
            output.push_str(&format!("{pc:#x} unresolved\n"))
        }
    }
    Ok(output)
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().map_err(|_| "arguments must be UTF-8"))
        .collect::<Result<Vec<_>, _>>();
    let args = match args {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    if !args.is_empty() {
        eprintln!("unexpected arguments");
        return ExitCode::from(2);
    }
    let result = input::text(io::stdin().lock(), 1024 * 1024)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|input| run(&input, &args));
    match result {
        Ok(output) => {
            use std::io::Write;
            match std::io::stdout().lock().write_all(output.as_bytes()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) if error.kind() == std::io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("stdout: {error}");
                    ExitCode::from(2)
                }
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn example() {
        assert_eq!(
            run(include_str!("../examples/input.txt"), &[]).unwrap(),
            "0x108 actor_poll+0x8\n0x120 unresolved\n0x135 dispatch+0x5\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("symbol 0x10 0x20 a\nsymbol 0x20 0x30 b", &[]).is_err());
    }
}
