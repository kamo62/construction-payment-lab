use std::collections::HashMap;
use std::fs;
use std::path::Path;

type Row = HashMap<String, String>;

fn parse_csv(input: &str) -> Result<Vec<Row>, String> {
    let mut lines = input.lines().filter(|line| !line.trim().is_empty());
    let headers: Vec<&str> = lines
        .next()
        .ok_or_else(|| "fixture has no header".to_string())?
        .split(',')
        .collect();
    if headers.iter().any(|header| header.trim().is_empty()) {
        return Err("fixture has an empty column name".to_string());
    }

    let mut rows = Vec::new();
    for (line_number, line) in lines.enumerate() {
        let values: Vec<&str> = line.split(',').collect();
        if values.len() != headers.len() {
            return Err(format!(
                "fixture row {} has {} values; expected {}",
                line_number + 2,
                values.len(),
                headers.len()
            ));
        }
        let row = headers
            .iter()
            .zip(values.iter())
            .map(|(header, value)| (header.trim().to_string(), value.trim().to_string()))
            .collect();
        rows.push(row);
    }
    if rows.is_empty() {
        return Err("fixture has no data rows".to_string());
    }
    Ok(rows)
}

fn load_fixture(name: &str) -> Result<Vec<Row>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    parse_csv(&contents)
}

fn one_row<'a>(name: &str, rows: &'a [Row]) -> Result<&'a Row, String> {
    if rows.len() != 1 {
        return Err(format!("{name} must contain exactly one data row"));
    }
    Ok(&rows[0])
}

fn field<'a>(row: &'a Row, name: &str) -> Result<&'a str, String> {
    row.get(name)
        .map(String::as_str)
        .ok_or_else(|| format!("missing fixture field {name}"))
}

fn money_cents(row: &Row, name: &str) -> Result<i64, String> {
    let raw = field(row, name)?;
    let (whole, fraction) = raw
        .split_once('.')
        .ok_or_else(|| format!("{name} must have two decimal places"))?;
    if fraction.len() != 2 {
        return Err(format!("{name} must have two decimal places"));
    }
    let whole = whole
        .parse::<i64>()
        .map_err(|error| format!("invalid amount in {name}: {error}"))?;
    let fraction = fraction
        .parse::<i64>()
        .map_err(|error| format!("invalid cents in {name}: {error}"))?;
    whole
        .checked_mul(100)
        .and_then(|value| value.checked_add(fraction))
        .ok_or_else(|| format!("amount out of range in {name}"))
}

fn format_rand(cents: i64) -> String {
    if cents < 0 {
        let positive = cents.abs();
        format!("-R{}.{:02}", positive / 100, positive % 100)
    } else {
        format!("R{}.{:02}", cents / 100, cents % 100)
    }
}

fn run() -> Result<String, String> {
    let requisitions = load_fixture("requisitions.csv")?;
    let requisition = one_row("requisitions.csv", &requisitions)?;
    let items = load_fixture("requisition_items.csv")?;
    let gross_cents: i64 = items
        .iter()
        .map(|row| money_cents(row, "work_completed_this_period"))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum();
    let retained_cents: i64 = items
        .iter()
        .map(|row| money_cents(row, "work_completed_retainage_retained_this_period"))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum();
    let payable_cents = gross_cents
        .checked_sub(retained_cents)
        .filter(|value| *value >= 0)
        .ok_or_else(|| "retention exceeds work completed".to_string())?;
    let claimed_cents = money_cents(requisition, "total_claimed_amount")?;
    if claimed_cents != gross_cents {
        return Err("total_claimed_amount must match this starter's gross work".to_string());
    }

    let variations = load_fixture("pending_variations.csv")?;
    let variation = one_row("pending_variations.csv", &variations)?;
    if field(variation, "illustrativeStatus")? != "pending" {
        return Err("starter variation must be pending".to_string());
    }

    Ok(format!(
        "Procore requisition {} ({}).\n\
         Gross work this period: {}\n\
         Retained this period: {}\n\
         Payable before tax: {}\n\
         Pending variation: {} {} (visible; excluded from this requisition).\n",
        field(requisition, "id")?,
        field(requisition, "status")?,
        format_rand(gross_cents),
        format_rand(retained_cents),
        format_rand(payable_cents),
        field(variation, "illustrativeVariationId")?,
        format_rand(money_cents(variation, "illustrativeAmountRand")?),
    ))
}

fn main() {
    match run() {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_case_matches_expected_output() {
        assert_eq!(run().unwrap(), include_str!("../expected/output.txt"));
    }
}
