use crate::game::difficulty::Difficulty;
use crate::puzzle::content::{code, log, metric};
use crate::puzzle::mutation::{self, MutationConfig};
use crate::puzzle::{CompareMode, ContentType, Language, Puzzle};
use rand::Rng;

pub fn generate_puzzle(
    mode: CompareMode,
    difficulty: Difficulty,
    content_type: ContentType,
    language: Option<Language>,
    rng: &mut impl Rng,
) -> Puzzle {
    match content_type {
        ContentType::Code => {
            let lang = language.unwrap_or(Language::Python);
            let templates = code::get_templates(lang);
            let template = &templates[rng.gen_range(0..templates.len())];
            let original: Vec<String> = template.iter().map(|s| s.to_string()).collect();

            let rng_val: f64 = rng.gen();
            let num_diffs = difficulty.calc_num_diffs(original.len(), content_type, rng_val);

            let config = MutationConfig {
                num_differences: num_diffs,
                allow_subtle: difficulty != Difficulty::Easy,
                allow_traps: mode == CompareMode::Semantic && difficulty != Difficulty::Easy,
            };
            let (modified, differences) =
                mutation::apply_mutations(&original, &config, mode, lang, rng);

            Puzzle {
                original,
                modified,
                differences,
                mode,
                content_type,
                language: Some(lang),
            }
        }
        ContentType::Log => {
            let templates = log::get_templates();
            let template = &templates[rng.gen_range(0..templates.len())];
            let original: Vec<String> = template.iter().map(|s| s.to_string()).collect();

            let rng_val: f64 = rng.gen();
            let num_diffs = difficulty.calc_num_diffs(original.len(), content_type, rng_val);
            let (modified, differences) = log::apply_log_mutations(&original, num_diffs, mode, rng);

            Puzzle {
                original,
                modified,
                differences,
                mode,
                content_type,
                language: None,
            }
        }
        ContentType::Metric => {
            let templates = metric::get_templates();
            let template = &templates[rng.gen_range(0..templates.len())];
            let original: Vec<String> = template.iter().map(|s| s.to_string()).collect();

            let rng_val: f64 = rng.gen();
            let num_diffs = difficulty.calc_num_diffs(original.len(), content_type, rng_val);
            let (modified, differences) =
                metric::apply_metric_mutations(&original, num_diffs, mode, rng);

            Puzzle {
                original,
                modified,
                differences,
                mode,
                content_type,
                language: None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    #[test]
    fn code_puzzle_has_differences() {
        let mut rng = StdRng::seed_from_u64(42);
        let puzzle = generate_puzzle(
            CompareMode::Exact,
            Difficulty::Medium,
            ContentType::Code,
            Some(Language::Python),
            &mut rng,
        );
        assert!(!puzzle.differences.is_empty());
        assert_eq!(puzzle.original.len(), puzzle.modified.len());
        assert_eq!(puzzle.content_type, ContentType::Code);
        assert!(puzzle.language.is_some());
    }

    #[test]
    fn log_puzzle_generates() {
        let mut rng = StdRng::seed_from_u64(123);
        let puzzle = generate_puzzle(
            CompareMode::Exact,
            Difficulty::Easy,
            ContentType::Log,
            None,
            &mut rng,
        );
        assert!(!puzzle.original.is_empty());
        assert_eq!(puzzle.content_type, ContentType::Log);
        assert!(puzzle.language.is_none());
    }

    #[test]
    fn metric_puzzle_generates() {
        let mut rng = StdRng::seed_from_u64(456);
        let puzzle = generate_puzzle(
            CompareMode::Semantic,
            Difficulty::Hard,
            ContentType::Metric,
            None,
            &mut rng,
        );
        assert!(!puzzle.original.is_empty());
        assert_eq!(puzzle.content_type, ContentType::Metric);
    }

    #[test]
    fn all_languages_produce_puzzles() {
        for lang in Language::ALL {
            let mut rng = StdRng::seed_from_u64(99);
            let puzzle = generate_puzzle(
                CompareMode::Exact,
                Difficulty::Medium,
                ContentType::Code,
                Some(lang),
                &mut rng,
            );
            assert!(!puzzle.original.is_empty(), "Empty puzzle for {:?}", lang);
        }
    }

    #[test]
    fn semantic_mode_may_include_traps() {
        let mut rng = StdRng::seed_from_u64(777);
        let puzzle = generate_puzzle(
            CompareMode::Semantic,
            Difficulty::Hard,
            ContentType::Code,
            Some(Language::Python),
            &mut rng,
        );
        // At least verify it generates without panic; traps are probabilistic
        assert!(!puzzle.differences.is_empty());
    }
}
