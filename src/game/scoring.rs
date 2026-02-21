use crate::game::difficulty::Difficulty;
use crate::puzzle::Puzzle;
use std::collections::HashSet;

pub struct ScoreResult {
    pub correct: Vec<usize>,
    pub wrong: Vec<usize>,
    pub missed: Vec<usize>,
    pub base_score: i32,
    pub time_bonus: i32,
    pub total_score: i32,
    pub accuracy: f64,
}

pub fn calculate_score(
    puzzle: &Puzzle,
    marked: &HashSet<usize>,
    elapsed_secs: u64,
    difficulty: Difficulty,
) -> ScoreResult {
    let answer_lines: HashSet<usize> = puzzle
        .differences
        .iter()
        .filter(|d| d.kind.is_real_difference(&puzzle.mode))
        .map(|d| d.line)
        .collect();

    let correct: Vec<usize> = marked.intersection(&answer_lines).copied().collect();
    let wrong: Vec<usize> = marked.difference(&answer_lines).copied().collect();
    let missed: Vec<usize> = answer_lines.difference(marked).copied().collect();

    let base_score = (correct.len() as i32 * 100) - (wrong.len() as i32 * 50);

    let threshold = difficulty.time_bonus_threshold_secs();
    let time_bonus = if elapsed_secs < threshold {
        ((threshold - elapsed_secs) as i32) * 2
    } else {
        0
    };

    let total = answer_lines.len();
    let accuracy = if total > 0 {
        correct.len() as f64 / total as f64
    } else {
        1.0
    };

    ScoreResult {
        correct,
        wrong,
        missed,
        base_score,
        time_bonus,
        total_score: (base_score + time_bonus).max(0),
        accuracy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::puzzle::{CompareMode, ContentType, DiffKind, Difference};

    fn make_puzzle(diffs: Vec<(usize, DiffKind)>) -> Puzzle {
        Puzzle {
            original: vec!["a".into(); 10],
            modified: vec!["b".into(); 10],
            differences: diffs
                .into_iter()
                .map(|(line, kind)| Difference {
                    line,
                    kind,
                    explanation: String::new(),
                })
                .collect(),
            mode: CompareMode::Exact,
            content_type: ContentType::Code,
            language: None,
        }
    }

    #[test]
    fn perfect_score() {
        let puzzle = make_puzzle(vec![
            (1, DiffKind::ValueChange),
            (5, DiffKind::OperatorChange),
        ]);
        let marked: HashSet<usize> = [1, 5].into();
        let result = calculate_score(&puzzle, &marked, 10, Difficulty::Easy);
        assert_eq!(result.correct.len(), 2);
        assert_eq!(result.wrong.len(), 0);
        assert_eq!(result.missed.len(), 0);
        assert_eq!(result.base_score, 200);
        assert!((result.accuracy - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn wrong_marks_penalized() {
        let puzzle = make_puzzle(vec![(3, DiffKind::CharChange)]);
        let marked: HashSet<usize> = [3, 7].into();
        let result = calculate_score(&puzzle, &marked, 100, Difficulty::Easy);
        assert_eq!(result.correct.len(), 1);
        assert_eq!(result.wrong.len(), 1);
        assert_eq!(result.base_score, 50); // 100 - 50
    }

    #[test]
    fn missed_diffs() {
        let puzzle = make_puzzle(vec![
            (1, DiffKind::ValueChange),
            (5, DiffKind::OperatorChange),
        ]);
        let marked: HashSet<usize> = [1].into();
        let result = calculate_score(&puzzle, &marked, 100, Difficulty::Medium);
        assert_eq!(result.missed.len(), 1);
        assert!((result.accuracy - 0.5).abs() < f64::EPSILON);
    }

    #[test]
    fn time_bonus_applied() {
        let puzzle = make_puzzle(vec![(0, DiffKind::ValueChange)]);
        let marked: HashSet<usize> = [0].into();
        let result = calculate_score(&puzzle, &marked, 10, Difficulty::Easy);
        // Easy threshold=30, elapsed=10 → bonus = (30-10)*2 = 40
        assert_eq!(result.time_bonus, 40);
        assert_eq!(result.total_score, 140);
    }

    #[test]
    fn no_time_bonus_when_slow() {
        let puzzle = make_puzzle(vec![(0, DiffKind::ValueChange)]);
        let marked: HashSet<usize> = [0].into();
        let result = calculate_score(&puzzle, &marked, 999, Difficulty::Easy);
        assert_eq!(result.time_bonus, 0);
    }

    #[test]
    fn semantic_mode_ignores_traps() {
        let puzzle = Puzzle {
            original: vec!["a".into(); 10],
            modified: vec!["b".into(); 10],
            differences: vec![
                Difference {
                    line: 1,
                    kind: DiffKind::LogicChange,
                    explanation: String::new(),
                },
                Difference {
                    line: 3,
                    kind: DiffKind::SemanticEquivalent,
                    explanation: String::new(),
                },
            ],
            mode: CompareMode::Semantic,
            content_type: ContentType::Code,
            language: None,
        };
        // Mark only the real difference (line 1), not the trap (line 3)
        let marked: HashSet<usize> = [1].into();
        let result = calculate_score(&puzzle, &marked, 10, Difficulty::Medium);
        assert_eq!(result.correct.len(), 1);
        assert_eq!(result.wrong.len(), 0);
        assert!((result.accuracy - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn total_score_never_negative() {
        let puzzle = make_puzzle(vec![]);
        let marked: HashSet<usize> = [0, 1, 2, 3, 4].into();
        let result = calculate_score(&puzzle, &marked, 100, Difficulty::Hard);
        assert_eq!(result.total_score, 0); // -250 clamped to 0
    }
}
