use std::io::{self, Read};
use std::process::ExitCode;

fn rows(input: &str) -> impl Iterator<Item = (usize, Vec<&str>)> {
    input.lines().enumerate().filter_map(|(i, line)| {
        let line = line.trim();
        (!line.is_empty() && !line.starts_with('#'))
            .then(|| (i + 1, line.split_ascii_whitespace().collect()))
    })
}
fn number<T: std::str::FromStr>(value: &str, line: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("line {line}: invalid number {value}"))
}

fn run(input: &str, _args: &[String]) -> Result<String, String> {
    let records: Vec<_> = rows(input).collect();
    let [(line, fields)] = records.as_slice() else {
        return Err("expected one interval record".into());
    };
    let [a, b, c, d, e, f] = fields.as_slice() else {
        return Err("expected six bounds".into());
    };
    let parse = |s: &str| number::<i64>(s, *line).map(i128::from);
    let (a, b, c, d, e, f) = (
        parse(a)?,
        parse(b)?,
        parse(c)?,
        parse(d)?,
        parse(e)?,
        parse(f)?,
    );
    if a > b || c > d || e > f {
        return Err("inverted interval".into());
    }
    for (state, delta) in [(a, c), (b, d)] {
        let result = state + delta;
        if !(e..=f).contains(&result) {
            return Ok(format!(
                "counterexample state={state} delta={delta} result={result}\n"
            ));
        }
    }
    Ok("invariant holds for declared intervals\n".into())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = String::new();
    let result = io::stdin()
        .read_to_string(&mut input)
        .map_err(|error| format!("stdin: {error}"))
        .and_then(|_| run(&input, &args));
    match result {
        Ok(output) => {
            print!("{output}");
            ExitCode::SUCCESS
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
            "counterexample state=3 delta=2 result=5\n"
        );
    }
    #[test]
    fn rejects_bad_input() {
        assert!(run("2 1 0 0 0 1", &[]).is_err());
    }
}
