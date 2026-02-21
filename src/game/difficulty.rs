use crate::puzzle::ContentType;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Difficulty {
    Easy,
    Medium,
    Hard,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [Difficulty::Easy, Difficulty::Medium, Difficulty::Hard];

    pub fn label(&self) -> &str {
        match self {
            Difficulty::Easy => "Easy",
            Difficulty::Medium => "Medium",
            Difficulty::Hard => "Hard",
        }
    }

    pub fn time_bonus_threshold_secs(&self) -> u64 {
        match self {
            Difficulty::Easy => 30,
            Difficulty::Medium => 60,
            Difficulty::Hard => 120,
        }
    }

    /// 난이도별 base 차이 수 범위 (min, max)
    fn base_range(&self) -> (usize, usize) {
        match self {
            Difficulty::Easy => (1, 3),
            Difficulty::Medium => (2, 5),
            Difficulty::Hard => (4, 7),
        }
    }

    /// 템플릿 줄 수에 비례하여 차이 수를 계산.
    /// 긴 템플릿은 범위 상단, 짧은 템플릿은 범위 하단으로 치우침.
    pub fn calc_num_diffs(
        &self,
        template_lines: usize,
        content_type: ContentType,
        rng_val: f64, // 0.0..1.0
    ) -> usize {
        let (min, max) = self.base_range();

        // 콘텐츠 타입별 기준 줄 수 (이 정도면 "보통 크기")
        let baseline = match content_type {
            ContentType::Code => 20,
            ContentType::Log => 12,
            ContentType::Metric => 10,
        };

        // 템플릿이 baseline 대비 얼마나 큰지 → 0.0~1.0 비율
        let size_ratio = (template_lines as f64 / baseline as f64).clamp(0.5, 2.0);

        // 비율에 따라 범위 내 위치 결정 (큰 템플릿 → 상단)
        let size_bias = (size_ratio - 0.5) / 1.5; // 0.0 ~ 1.0

        // 랜덤 + 크기 바이어스를 섞어서 범위 내 위치 결정
        let t = (rng_val * 0.6 + size_bias * 0.4).clamp(0.0, 1.0);
        let raw = min as f64 + t * (max - min) as f64;

        // 비공백 줄의 절반을 넘지 않도록
        let upper_bound = (template_lines / 2).max(1);
        let effective_max = max.min(upper_bound);
        let effective_min = min.min(effective_max);
        (raw.round() as usize).clamp(effective_min, effective_max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn easy_short_template() {
        // 8줄짜리 짧은 템플릿 + Easy → 1~3 범위, 상한 4(=8/2)
        let n = Difficulty::Easy.calc_num_diffs(8, ContentType::Code, 0.0);
        assert!((1..=3).contains(&n));
    }

    #[test]
    fn hard_long_template() {
        // 40줄짜리 긴 템플릿 + Hard → 4~7 범위
        let n = Difficulty::Hard.calc_num_diffs(40, ContentType::Code, 1.0);
        assert!((4..=7).contains(&n));
    }

    #[test]
    fn never_exceeds_half_lines() {
        // 4줄짜리 아주 짧은 템플릿 → 최대 2개
        let n = Difficulty::Hard.calc_num_diffs(4, ContentType::Metric, 1.0);
        assert!(n <= 2);
    }

    #[test]
    fn range_varies_with_rng() {
        let a = Difficulty::Medium.calc_num_diffs(20, ContentType::Log, 0.0);
        let b = Difficulty::Medium.calc_num_diffs(20, ContentType::Log, 1.0);
        // 서로 다를 수 있음 (같을 수도 있지만 범위 내)
        assert!((2..=5).contains(&a));
        assert!((2..=5).contains(&b));
    }
}
