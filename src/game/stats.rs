use crate::game::difficulty::Difficulty;
use crate::puzzle::CompareMode;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct PlayerStats {
    pub total_games: u32,
    pub total_score: i64,
    pub total_correct: u32,
    pub total_wrong: u32,
    pub total_missed: u32,
    pub games_by_mode: ModeStats,
    pub games_by_difficulty: DifficultyStats,
    pub best_score: i32,
    pub best_accuracy: f64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct ModeStats {
    pub exact: u32,
    pub semantic: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct DifficultyStats {
    pub easy: u32,
    pub medium: u32,
    pub hard: u32,
}

pub struct GameResult {
    pub mode: CompareMode,
    pub difficulty: Difficulty,
    pub score: i32,
    pub correct: u32,
    pub wrong: u32,
    pub missed: u32,
    pub accuracy: f64,
}

impl PlayerStats {
    pub fn record_game(&mut self, result: &GameResult) {
        self.total_games += 1;
        self.total_score += result.score as i64;
        self.total_correct += result.correct;
        self.total_wrong += result.wrong;
        self.total_missed += result.missed;

        match result.mode {
            CompareMode::Exact => self.games_by_mode.exact += 1,
            CompareMode::Semantic => self.games_by_mode.semantic += 1,
        }
        match result.difficulty {
            Difficulty::Easy => self.games_by_difficulty.easy += 1,
            Difficulty::Medium => self.games_by_difficulty.medium += 1,
            Difficulty::Hard => self.games_by_difficulty.hard += 1,
        }

        if result.score > self.best_score {
            self.best_score = result.score;
        }
        if result.accuracy > self.best_accuracy {
            self.best_accuracy = result.accuracy;
        }
    }

    pub fn average_score(&self) -> f64 {
        if self.total_games == 0 {
            0.0
        } else {
            self.total_score as f64 / self.total_games as f64
        }
    }

    pub fn overall_accuracy(&self) -> f64 {
        let total = self.total_correct + self.total_missed;
        if total == 0 {
            0.0
        } else {
            self.total_correct as f64 / total as f64
        }
    }

    pub fn load() -> Self {
        let path = stats_path();
        if path.exists() {
            let data = std::fs::read_to_string(&path).unwrap_or_default();
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) {
        let path = stats_path();
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(data) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(&path, data);
        }
    }
}

fn stats_path() -> PathBuf {
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".diff-detective")
        .join("stats.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_result(score: i32, correct: u32, wrong: u32, missed: u32) -> GameResult {
        GameResult {
            mode: CompareMode::Exact,
            difficulty: Difficulty::Medium,
            score,
            correct,
            wrong,
            missed,
            accuracy: if correct + missed > 0 {
                correct as f64 / (correct + missed) as f64
            } else {
                1.0
            },
        }
    }

    #[test]
    fn record_increments_totals() {
        let mut stats = PlayerStats::default();
        stats.record_game(&sample_result(150, 2, 0, 1));
        assert_eq!(stats.total_games, 1);
        assert_eq!(stats.total_score, 150);
        assert_eq!(stats.total_correct, 2);
        assert_eq!(stats.total_missed, 1);
    }

    #[test]
    fn best_score_tracks_maximum() {
        let mut stats = PlayerStats::default();
        stats.record_game(&sample_result(100, 1, 0, 0));
        stats.record_game(&sample_result(300, 3, 0, 0));
        stats.record_game(&sample_result(50, 1, 1, 0));
        assert_eq!(stats.best_score, 300);
    }

    #[test]
    fn average_score_calculation() {
        let mut stats = PlayerStats::default();
        stats.record_game(&sample_result(100, 1, 0, 0));
        stats.record_game(&sample_result(200, 2, 0, 0));
        assert!((stats.average_score() - 150.0).abs() < f64::EPSILON);
    }

    #[test]
    fn overall_accuracy_calculation() {
        let mut stats = PlayerStats::default();
        stats.record_game(&sample_result(100, 3, 0, 1)); // 3/4
        stats.record_game(&sample_result(100, 2, 0, 0)); // 2/2
                                                         // total_correct=5, total_missed=1, accuracy = 5/6
        assert!((stats.overall_accuracy() - 5.0 / 6.0).abs() < 0.01);
    }

    #[test]
    fn mode_and_difficulty_tracking() {
        let mut stats = PlayerStats::default();
        stats.record_game(&GameResult {
            mode: CompareMode::Exact,
            difficulty: Difficulty::Easy,
            score: 100,
            correct: 1,
            wrong: 0,
            missed: 0,
            accuracy: 1.0,
        });
        stats.record_game(&GameResult {
            mode: CompareMode::Semantic,
            difficulty: Difficulty::Hard,
            score: 200,
            correct: 2,
            wrong: 0,
            missed: 0,
            accuracy: 1.0,
        });
        assert_eq!(stats.games_by_mode.exact, 1);
        assert_eq!(stats.games_by_mode.semantic, 1);
        assert_eq!(stats.games_by_difficulty.easy, 1);
        assert_eq!(stats.games_by_difficulty.hard, 1);
    }

    #[test]
    fn default_stats_are_zero() {
        let stats = PlayerStats::default();
        assert_eq!(stats.total_games, 0);
        assert!((stats.average_score() - 0.0).abs() < f64::EPSILON);
        assert!((stats.overall_accuracy() - 0.0).abs() < f64::EPSILON);
    }
}
