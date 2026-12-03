//! Native dispatch results for the cross-language fixture replays.
use core::error::Error;
use ricemath_elliptic_modular::Float;
use ricemath_elliptic_modular_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};

type Result<T> = core::result::Result<T, Box<dyn Error>>;

fn field<'a>(row: &[&'a str], i: usize) -> Result<&'a str> {
    row.get(i).copied().ok_or_else(|| "missing column".into())
}

fn number(row: &[&str], i: usize) -> Result<f64> {
    let text = field(row, i)?;
    Ok(if text == "-" { 0.0 } else { text.parse()? })
}

fn numbers(row: &[&str], indices: &[usize]) -> Result<Vec<f64>> {
    indices.iter().map(|i| number(row, *i)).collect()
}

fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".to_owned();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(",")
}

fn emit<T: Float>(
    out: &mut impl Write,
    name: &str,
    case: &str,
    args: &[f64],
    expected: &str,
) -> Result<()> {
    let function = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == name.as_bytes())
        .ok_or("unknown fixture function")?;
    let mut results = Vec::new();
    let (status, input) = match call::<T>(u32::try_from(function)?, args, &mut results) {
        Ok(()) => (0, String::new()),
        Err(Fault::BadCall(why)) => return Err(format!("{case} {name}: BadCall: {why}").into()),
        Err(Fault::Core(fault)) => {
            let detail = fault.detail();
            let bytes: Vec<_> = detail
                .field
                .iter()
                .take_while(|c| **c != 0)
                .map(|c| c.to_ne_bytes()[0])
                .collect();
            (detail.code, String::from_utf8(bytes)?)
        }
    };
    let actual = match status & 255 {
        0 => "-".to_owned(),
        1 => format!("InvalidInput:{input}"),
        2 => format!("Unsupported:{input}"),
        3 => "NoValue".to_owned(),
        4 => "NoConvergence".to_owned(),
        _ => return Err(format!("{case}: unknown status {status}").into()),
    };
    let want = match expected {
        "ok" | "-" => "-".to_owned(),
        s if s.contains(':') || s.starts_with("No") => s.to_owned(),
        s => format!("InvalidInput:{s}"),
    };
    if actual != want {
        return Err(format!("{case} {name}: expected {want}, got {actual}").into());
    }
    let kind = if T::MANTISSA_DIGITS == 53 {
        "f64"
    } else {
        "f32"
    };
    let input = if input.is_empty() { "-" } else { &input };
    writeln!(
        out,
        "R\t{kind}\t{function}\t{case}\t{}\t{}\t{status}\t{input}",
        bits(args),
        bits(&results)
    )?;
    Ok(())
}

fn value_calls<'a>(row: &[&'a str]) -> Result<(Vec<&'a str>, Vec<f64>, &'a str)> {
    let key = field(row, 0)?;
    let indices: &[usize] = match key {
        "ellipk" | "ellipe" | "nome" | "parameter_from_nome" => &[1],
        "jacobi_sn" | "jacobi_cn" | "jacobi_dn" | "jacobi_am" => &[1, 3],
        "jacobi_sn_complex" | "jacobi_cn_complex" | "jacobi_dn_complex" => &[1, 2, 3],
        "theta1" | "theta2" | "theta3" | "theta4" => &[1, 2, 3, 4],
        _ => &[1, 2],
    };
    let mut names = vec![key];
    if key == "jacobi_sn" {
        names.push("jacobi_sn_cn_dn");
    }
    if key == "jacobi_sn_complex" {
        names.push("jacobi_sn_cn_dn_complex");
    }
    let args = indices
        .iter()
        .map(|i| number(row, *i))
        .collect::<Result<Vec<_>>>()?;
    Ok((names, args, field(row, 10)?))
}

fn replay<T: Float>(out: &mut impl Write, table: &str, data: &str) -> Result<usize> {
    let mut count = 0;
    for (line, text) in data.lines().enumerate() {
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let row: Vec<_> = text.split('\t').collect();
        let key = field(&row, 0)?;
        if matches!(key, "function" | "tau" | "key") {
            continue;
        }
        let case = format!("{table}:{}", line + 1);
        let nums = |indices: &[usize]| numbers(&row, indices);
        let (names, args, expected): (Vec<&str>, Vec<f64>, &str) = match table {
            "reduce" => (vec!["reduce_tau"], nums(&[0, 1])?, field(&row, 12)?),
            "values" | "e2" => value_calls(&row)?,
            "incomplete" => {
                let indices: &[usize] = if matches!(key, "carlson_rf" | "carlson_rd") {
                    &[1, 2, 3]
                } else {
                    &[1, 2]
                };
                (vec![key], nums(indices)?, field(&row, 4)?)
            }
            "third_kind" => {
                let indices: &[usize] = match key {
                    "carlson_rj" => &[1, 2, 3, 4],
                    "carlson_rg" | "ellippi_incomplete" => &[1, 2, 3],
                    _ => &[1, 2],
                };
                (vec![key], nums(indices)?, field(&row, 5)?)
            }
            "jacobi_inverse" => (vec![key], nums(&[1, 2])?, field(&row, 3)?),
            "jacobi_any_m" => (
                vec![
                    "jacobi_sn_cn_dn_any_m",
                    "jacobi_sn_any_m",
                    "jacobi_cn_any_m",
                    "jacobi_dn_any_m",
                ],
                nums(&[1, 2])?,
                field(&row, 12)?,
            ),
            "theta_prime" => (
                vec![
                    "theta1_prime",
                    "theta2_prime",
                    "theta3_prime",
                    "theta4_prime",
                ],
                nums(&[1, 2, 3, 4])?,
                field(&row, 5)?,
            ),
            "theta_tau" => (vec!["theta_tau"], nums(&[1, 2, 3, 4])?, field(&row, 5)?),
            "weierstrass" if key == "weierstrass_g2" => (
                vec!["weierstrass_g2", "weierstrass_g3"],
                nums(&[3, 4])?,
                field(&row, 5)?,
            ),
            "weierstrass" => (
                vec!["weierstrass_p", "weierstrass_p_prime"],
                nums(&[1, 2, 3, 4])?,
                field(&row, 5)?,
            ),
            "weierstrass_zeta" => (
                vec!["weierstrass_zeta", "weierstrass_sigma"],
                nums(&[1, 2, 3, 4])?,
                field(&row, 5)?,
            ),
            _ => return Err("unknown fixture table".into()),
        };
        for name in names {
            emit::<T>(out, name, &case, &args, expected)?;
            count += 1;
        }
    }
    Ok(count)
}

fn main() -> Result<()> {
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! table {
        ($folder:literal, $name:literal) => {
            count += replay::<f64>(
                &mut out,
                $name,
                include_str!(concat!("../../tests/", $folder, "/", $name, ".tsv")),
            )?;
            count += replay::<f32>(
                &mut out,
                $name,
                include_str!(concat!("../../tests/", $folder, "/", $name, "_f32.tsv")),
            )?;
        };
    }
    table!("fixtures", "reduce");
    table!("fixtures", "values");
    table!("data", "e2");
    table!("data", "incomplete");
    table!("data", "third_kind");
    table!("data", "jacobi_any_m");
    table!("data", "jacobi_inverse");
    table!("data", "theta_prime");
    table!("data", "theta_tau");
    table!("data", "weierstrass");
    table!("data", "weierstrass_zeta");
    writeln!(out, "END {count}")?;
    out.flush()?;
    Ok(())
}
