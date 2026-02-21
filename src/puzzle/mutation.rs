use crate::puzzle::{CompareMode, DiffKind, Difference, Language};
use rand::Rng;

type MutationFn = fn(
    &[String],
    usize,
    Language,
    &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)>;

#[allow(dead_code)]
pub struct MutationConfig {
    pub num_differences: usize,
    pub allow_subtle: bool,
    pub allow_traps: bool,
}

pub fn apply_mutations(
    lines: &[String],
    config: &MutationConfig,
    mode: CompareMode,
    language: Language,
    rng: &mut impl Rng,
) -> (Vec<String>, Vec<Difference>) {
    let mut modified = lines.to_vec();
    let mut differences = Vec::new();
    let mut used_lines: std::collections::HashSet<usize> = std::collections::HashSet::new();

    let non_empty: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, _)| i)
        .collect();

    if non_empty.is_empty() {
        return (modified, differences);
    }

    let strategies: Vec<MutationFn> = match mode {
        CompareMode::Exact => vec![
            mutate_value_change,
            mutate_operator_change,
            mutate_char_typo,
            mutate_whitespace,
        ],
        CompareMode::Semantic => vec![
            mutate_logic_change,
            mutate_operator_change,
            mutate_semantic_equivalent,
            mutate_comment_change,
        ],
    };

    let mut attempts = 0;
    while differences.len() < config.num_differences && attempts < config.num_differences * 10 {
        attempts += 1;
        let line_idx = non_empty[rng.gen_range(0..non_empty.len())];
        if used_lines.contains(&line_idx) {
            continue;
        }

        let strat_idx = rng.gen_range(0..strategies.len());
        let strategy = strategies[strat_idx];

        let mut rng_fn = |max: u32| -> u32 { rng.gen_range(0..max) };
        if let Some((new_line, kind, explanation)) =
            strategy(&modified, line_idx, language, &mut rng_fn)
        {
            modified[line_idx] = new_line;
            used_lines.insert(line_idx);
            differences.push(Difference {
                line: line_idx,
                kind,
                explanation,
            });
        }
    }

    differences.sort_by_key(|d| d.line);
    (modified, differences)
}

fn mutate_value_change(
    lines: &[String],
    idx: usize,
    _lang: Language,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];

    // Find numbers in the line
    let mut num_positions: Vec<(usize, usize)> = Vec::new();
    let mut i = 0;
    let bytes = line.as_bytes();

    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == b'.') {
                i += 1;
            }
            num_positions.push((start, i));
        } else {
            i += 1;
        }
    }

    if num_positions.is_empty() {
        return None;
    }

    let (start, end) = num_positions[rng(num_positions.len() as u32) as usize];
    let num_str = &line[start..end];

    let new_num = if let Ok(n) = num_str.parse::<i64>() {
        let delta = if n == 0 { 1 } else { (rng(3) as i64) + 1 };
        if rng(2) == 0 {
            format!("{}", n + delta)
        } else {
            format!("{}", n - delta)
        }
    } else {
        return None;
    };

    let new_line = format!("{}{}{}", &line[..start], new_num, &line[end..]);
    Some((
        new_line,
        DiffKind::ValueChange,
        format!("Value changed: '{}' -> '{}'", num_str, new_num),
    ))
}

fn mutate_operator_change(
    lines: &[String],
    idx: usize,
    _lang: Language,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let operators = vec![
        (">=", ">"),
        (">", ">="),
        ("<=", "<"),
        ("<", "<="),
        ("==", "!="),
        ("!=", "=="),
        ("&&", "||"),
        ("||", "&&"),
        (" and ", " or "),
        (" or ", " and "),
        ("+=", "-="),
        ("-=", "+="),
    ];

    for &(from, to) in &operators {
        if let Some(pos) = line.find(from) {
            // Avoid matching >= when looking for >
            if from == ">" && pos > 0 && &line[pos - 1..pos] == "=" {
                continue;
            }
            if from == "<" && line[pos + 1..].starts_with('=') {
                continue;
            }
            let new_line = format!("{}{}{}", &line[..pos], to, &line[pos + from.len()..]);
            return Some((
                new_line,
                DiffKind::OperatorChange,
                format!("Operator changed: '{}' -> '{}'", from, to),
            ));
        }
    }
    None
}

fn mutate_char_typo(
    lines: &[String],
    idx: usize,
    _lang: Language,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let alpha_positions: Vec<usize> = line
        .char_indices()
        .filter(|(_, c)| c.is_ascii_alphabetic())
        .map(|(i, _)| i)
        .collect();

    if alpha_positions.len() < 3 {
        return None;
    }

    // Swap two adjacent alphabetic characters
    let pos_idx = rng((alpha_positions.len() - 1) as u32) as usize;
    let p1 = alpha_positions[pos_idx];
    let p2 = alpha_positions[pos_idx + 1];

    if p2 - p1 != 1 {
        return None;
    }

    let mut chars: Vec<char> = line.chars().collect();
    let c1 = chars[p1];
    let c2 = chars[p2];
    if c1 == c2 {
        return None;
    }
    chars.swap(p1, p2);
    let new_line: String = chars.into_iter().collect();
    Some((
        new_line,
        DiffKind::CharChange,
        format!("Characters swapped: '{}{}' -> '{}{}'", c1, c2, c2, c1),
    ))
}

fn mutate_whitespace(
    lines: &[String],
    idx: usize,
    _lang: Language,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let leading = line.len() - line.trim_start().len();
    if leading == 0 {
        return None;
    }

    let delta = if rng(2) == 0 { 1 } else { -1i32 };
    let new_leading = (leading as i32 + delta).max(0) as usize;
    let new_line = format!("{}{}", " ".repeat(new_leading), line.trim_start());
    Some((
        new_line,
        DiffKind::WhitespaceChange,
        format!("Indentation changed: {} -> {} spaces", leading, new_leading),
    ))
}

fn mutate_logic_change(
    lines: &[String],
    idx: usize,
    lang: Language,
    rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    // Reuse operator change but label as LogicChange
    let result = mutate_operator_change(lines, idx, lang, rng)?;
    Some((result.0, DiffKind::LogicChange, result.2))
}

fn mutate_semantic_equivalent(
    lines: &[String],
    idx: usize,
    _lang: Language,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];

    // Variable name synonym replacement
    let synonyms = vec![
        ("count", "cnt"),
        ("cnt", "count"),
        ("result", "res"),
        ("res", "result"),
        ("index", "idx"),
        ("idx", "index"),
        ("value", "val"),
        ("val", "value"),
        ("temp", "tmp"),
        ("tmp", "temp"),
        ("length", "len"),
        ("maximum", "max_val"),
        ("minimum", "min_val"),
    ];

    for &(from, to) in &synonyms {
        if line.contains(from) {
            let new_line = line.replacen(from, to, 1);
            return Some((
                new_line,
                DiffKind::SemanticEquivalent,
                format!(
                    "Variable renamed: '{}' -> '{}' (semantic equivalent - NOT a real difference)",
                    from, to
                ),
            ));
        }
    }

    None
}

fn mutate_comment_change(
    lines: &[String],
    idx: usize,
    lang: Language,
    _rng: &mut dyn FnMut(u32) -> u32,
) -> Option<(String, DiffKind, String)> {
    let line = &lines[idx];
    let comment_prefix = match lang {
        Language::Python | Language::Yaml => "#",
        _ => "//",
    };

    // Add a comment to the end of a line
    if !line.contains(comment_prefix) && !line.trim().is_empty() {
        let new_line = format!("{}  {} updated", line, comment_prefix);
        return Some((
            new_line,
            DiffKind::SemanticEquivalent,
            "Comment added (semantic equivalent - NOT a real difference)".to_string(),
        ));
    }

    None
}
