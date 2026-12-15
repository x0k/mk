use std::collections::HashSet;
use std::iter;

use glob::{Pattern, PatternError};

use super::chars::*;
use super::node::Node;
use super::segments_scanner::SegmentsScanner;

pub fn matching_segments<'a>(
    segments: impl Iterator<Item = &'a str>,
    pattern_str: &str,
) -> Result<Vec<&'a str>, PatternError> {
    let pattern = Pattern::new(pattern_str)?;
    Ok(segments
        .filter(|segment| pattern.matches(segment))
        .collect())
}

fn resolve_glob_pattern<'a>(segments: &[&'a str], pattern_str: &'a str) -> HashSet<&'a str> {
    match matching_segments(segments.iter().copied(), pattern_str) {
        Ok(matched) => matched.into_iter().collect(),
        Err(_) => HashSet::from([pattern_str]),
    }
}

pub fn desugar(content: &str) -> String {
    let nodes: Vec<_> = SegmentsScanner::new(content).collect();
    let segments: Vec<_> = nodes
        .iter()
        .filter_map(|n| match n {
            Node::Segment { name, .. } => Some(*name),
            _ => None,
        })
        .collect();
    nodes
        .into_iter()
        .map(|n| match n {
            Node::Content(c) => c.to_string(),
            Node::Segment {
                name,
                content,
                dependencies,
                ..
            } => {
                format!(
                    "{}:{}\n{}",
                    name,
                    iter::once("")
                        .chain(dependencies.into_iter().flat_map(|d| {
                            if !contains_glob_pattern_symbols(d) {
                                return vec![d].into_iter();
                            }
                            let mut segments = resolve_glob_pattern(&segments, d)
                                .into_iter()
                                // TODO: figure out how use HashSet into_iter directly
                                .collect::<Vec<_>>();
                            segments.sort();
                            segments.into_iter()
                        }))
                        .collect::<Vec<_>>()
                        .join(" "),
                    content
                )
            }
        })
        .collect::<Vec<_>>()
        .join("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_desugar_content() {
        assert_eq!(
            desugar("f/check:\nf/build:\nbuild: f/*"),
            "f/check:\nf/build:\nbuild: f/build f/check\n"
        );
    }
}
