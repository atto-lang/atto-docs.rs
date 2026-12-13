//! Deterministic Markdown projection of the shared help registry.
use atto_help::{parse, Entry};

fn append(out: &mut String, entry: &Entry<'_>) {
    out.push_str("## ");
    out.push_str(entry.name);
    out.push_str("\n\nStatus: ");
    out.push_str(entry.status.label());
    out.push_str("\n\n    ");
    out.push_str(entry.usage);
    out.push_str("\n\n");
}

/// Invalid registry data produces no document. Each usage is a literal
/// indented code block, not interpreted as a Markdown table or HTML.
pub fn markdown(input: &str) -> Result<String, &'static str> {
    let entries = parse(input)?;
    let mut output = String::from("# Atto CLI reference\n\nSource-observed inventory; not release qualification.\n\n");
    for entry in &entries {
        append(&mut output, entry);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_order_status_and_literal_usage() {
        let input = "a\tsource\tatto a [--flag x|y]\nb\tproposal\tatto b <ARG>\n";
        let result = markdown(input).unwrap();
        assert!(result.contains("## a\n\nStatus: source\n\n    atto a [--flag x|y]\n\n"));
        assert!(result.contains("## b\n\nStatus: proposal\n\n    atto b <ARG>\n\n"));
        assert!(result.find("## a").unwrap() < result.find("## b").unwrap());
        assert_eq!(markdown(input).unwrap(), result);
    }
    #[test]
    fn no_partial_output_on_rejected_registry() {
        for input in ["", "a\tsource\tatto a\na\tproposal\tatto a\n", "a\tqualified\tatto a\n"] {
            assert!(markdown(input).is_err());
        }
    }
    #[test]
    fn finite_projection_preserves_records_and_status() {
        let keys = ["a", "b", "c", "d", "e"];
        let statuses = ["source", "extension", "proposal"];
        let mut worlds = 0;
        for mask in 1u32..32 {
            let names: Vec<_> = keys.iter().copied().enumerate()
                .filter(|(i, _)| mask & (1 << i) != 0).map(|(_, k)| k).collect();
            for assignment in 0..3usize.pow(names.len() as u32) {
                worlds += 1;
                let mut n = assignment;
                let mut input = String::new();
                let mut expected = String::from("# Atto CLI reference\n\nSource-observed inventory; not release qualification.\n\n");
                for name in &names {
                    let status = statuses[n % 3];
                    n /= 3;
                    let usage = format!("atto {name} <ARG> [--value x|y]");
                    input.push_str(&format!("{name}\t{status}\t{usage}\n"));
                    expected.push_str(&format!("## {name}\n\nStatus: {status}\n\n    {usage}\n\n"));
                }
                assert_eq!(markdown(&input).unwrap(), expected);
            }
        }
        assert_eq!(worlds, 1023);
    }

    #[test]
    fn shared_docs_command_is_not_a_qualified_route() {
        let document = markdown(atto_help::REGISTRY).unwrap();
        assert!(document.contains("## docs\n\nStatus: proposal\n\n    atto docs [--markdown]\n\n"));
    }

    #[test]
    fn shared_snapshot_has_one_section_per_entry() {
        let entries = parse(atto_help::REGISTRY).unwrap();
        let document = markdown(atto_help::REGISTRY).unwrap();
        assert_eq!(document.lines().filter(|l| l.starts_with("## ")).count(), entries.len());
        for entry in entries {
            assert!(document.contains(&format!("## {}\n\nStatus: {}\n\n    {}\n\n",
                entry.name, entry.status.label(), entry.usage)));
        }
    }
}

/// Project a validated registry by literal command-name prefix.
/// All rows are validated before filtering; proposal status is retained.
/// This is a library operation, not a new qualified CLI option.
pub fn markdown_search(input: &str, prefix: &str) -> Result<String, &'static str> {
    if prefix.is_empty() || prefix.len() > 64
        || !prefix.as_bytes()[0].is_ascii_lowercase()
        || !prefix.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err("invalid command prefix");
    }
    let entries = parse(input)?;
    let mut output = String::from("# Atto CLI search\n\nSource-observed inventory; not release qualification.\n\n");
    let mut matched = false;
    for entry in &entries {
        if entry.name.starts_with(prefix) {
            append(&mut output, entry);
            matched = true;
        }
    }
    if !matched {
        output.push_str("No matching commands.\n");
    }
    Ok(output)
}

#[cfg(test)]
mod search_tests {
    use super::*;
    const INPUT: &str = "profile\tsource\tatto profile\nprofile-extra\tproposal\tatto profile-extra\ntrace\textension\tatto trace\n";
    #[test]
    fn preserves_literal_status_and_order() {
        let out = markdown_search(INPUT, "profile").unwrap();
        assert!(out.contains("## profile\n\nStatus: source"));
        assert!(out.contains("## profile-extra\n\nStatus: proposal"));
        assert!(!out.contains("## trace"));
        assert!(out.find("## profile\n").unwrap() < out.find("## profile-extra").unwrap());
        assert_eq!(out, markdown_search(INPUT, "profile").unwrap());
    }
    #[test]
    fn rejects_invalid_queries_and_hidden_invalid_rows() {
        for query in ["", "Profile", "#", "a b", "-a"] {
            assert!(markdown_search(INPUT, query).is_err());
        }
        assert!(markdown_search(INPUT, &"a".repeat(65)).is_err());
        assert!(markdown_search("profile\tsource\tatto profile\nz\tinvalid\tatto z\n", "profile").is_err());
    }
    #[test]
    fn no_match_is_explicit() {
        assert!(markdown_search(INPUT, "missing").unwrap().ends_with("No matching commands.\n"));
    }
}
